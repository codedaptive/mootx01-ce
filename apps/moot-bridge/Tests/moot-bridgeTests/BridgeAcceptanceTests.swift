import Darwin
import Foundation
import ObserverSink
import Testing
@testable import moot_bridge

/// A per-wait hang bound intended never to be reached by a correct wait, even under heavy load.
/// The test's own `.timeLimit` remains the outer guard.
let childHangBound: Duration = .seconds(45)
/// The same per-wait hang bound in seconds for `TimeInterval`-based waits.
let childHangBoundSeconds: TimeInterval = 45

/// Absolute path to the moot-bridge binary beside this package's running test
/// bundle or in its .build products, or nil when neither contains an executable.
private let mootBridgeBinPath: String? = bridgeBinaryPath()

/// Drains child output on a background thread so a full pipe cannot prevent exit.
private final class ChildOutput: @unchecked Sendable {
    private let lock = NSLock()
    private var bytes = Data()
    private let closed = DispatchSemaphore(value: 0)

    /// Starts draining immediately so a full child pipe cannot prevent its exit.
    init(_ handle: FileHandle) {
        Thread.detachNewThread { [self] in
            while true {
                let chunk = handle.availableData
                if chunk.isEmpty { break }
                lock.lock()
                bytes.append(chunk)
                lock.unlock()
            }
            closed.signal()
        }
    }
    /// Returns everything written once EOF arrives, or throws when the output stays
    /// open past the deadline (for example, stderr inherited by a surviving backend).
    /// Call once per collector: a successful wait consumes the close signal.
    func finish(within timeout: TimeInterval = childHangBoundSeconds) throws -> Data {
        guard closed.wait(timeout: .now() + timeout) == .success else {
            throw ChildOutputTimeout(description: "child output did not reach EOF within \(timeout) s; a descendant may still hold the pipe")
        }
        return lock.withLock { bytes }
    }
}

/// Locates the built moot-bridge binary beside the running moot-bridgeTests.xctest
/// bundle first, so the executable belongs to the active Xcode test build.
/// Match this package's bundle in `Bundle.allBundles`, not `Bundle.main`.
///
/// Without a bundle-adjacent executable, choose the newest modification date
/// among this package's .build/debug and .build/release executables; ties pick
/// debug. These `#filePath`-anchored products support other runners without
/// searching PATH or machine-specific locations. Returns nil if none is usable.
func bridgeBinaryPath() -> String? {
    if let testBundle = Bundle.allBundles.first(where: {
        $0.bundleURL.lastPathComponent == "moot-bridgeTests.xctest"
    }) {
        let candidate = testBundle.bundleURL.deletingLastPathComponent()
            .appendingPathComponent("moot-bridge").path
        if FileManager.default.isExecutableFile(atPath: candidate) {
            return candidate
        }
    }
    let pkgRoot = URL(fileURLWithPath: #filePath)
        .deletingLastPathComponent()   // moot-bridgeTests/
        .deletingLastPathComponent()   // Tests/
        .deletingLastPathComponent()   // package root
    return newestExecutable(among: ["debug", "release"].map { config in
        pkgRoot.appendingPathComponent(".build/\(config)/moot-bridge").path
    })
}

@Test("Executable fallback selects the newest product independent of candidate order")
func executableFallbackSelectsNewestProduct() throws {
    let manager = FileManager.default
    let scratch = manager.temporaryDirectory
        .appendingPathComponent("moot-bridge products-\(UUID().uuidString)")
    try manager.createDirectory(at: scratch, withIntermediateDirectories: true)
    defer { try? manager.removeItem(at: scratch) }

    let debug = scratch.appendingPathComponent("debug").path
    let release = scratch.appendingPathComponent("release").path
    let nonExecutable = scratch.appendingPathComponent("not-executable").path
    let missing = scratch.appendingPathComponent("missing").path
    for path in [debug, release, nonExecutable] {
        try Data("#!/bin/sh\nexit 0\n".utf8).write(to: URL(fileURLWithPath: path))
        try manager.setAttributes([.posixPermissions: path == nonExecutable ? 0o644 : 0o755],
                                  ofItemAtPath: path)
    }
    let older = Date(timeIntervalSince1970: 1_700_000_000)
    let newer = Date(timeIntervalSince1970: 1_700_000_100)
    try manager.setAttributes([.modificationDate: older], ofItemAtPath: debug)
    try manager.setAttributes([.modificationDate: newer], ofItemAtPath: release)
    try manager.setAttributes([.modificationDate: newer], ofItemAtPath: nonExecutable)

    #expect(newestExecutable(among: [debug, release]) == release)
    #expect(newestExecutable(among: [release, debug]) == release)
    #expect(newestExecutable(among: [nonExecutable, missing, debug]) == debug)
    #expect(newestExecutable(among: [missing, missing + "-also"]) == nil)

    try manager.setAttributes([.modificationDate: newer], ofItemAtPath: debug)
    #expect(newestExecutable(among: [debug, release]) == debug)
    #expect(newestExecutable(among: [release, debug]) == debug)
}

/// Chooses the newest executable with readable modification metadata. Equal dates
/// choose the lexicographically smaller path, so debug wins a debug/release tie
/// regardless of candidate order.
fileprivate func newestExecutable(among candidates: [String]) -> String? {
    let manager = FileManager.default
    var newest: (path: String, modified: Date)?
    for path in candidates {
        guard manager.isExecutableFile(atPath: path),
              let attributes = try? manager.attributesOfItem(atPath: path),
              let modified = attributes[.modificationDate] as? Date else { continue }
        if let current = newest,
           modified < current.modified || (modified == current.modified && path >= current.path) {
            continue
        }
        newest = (path, modified)
    }
    return newest?.path
}

/// Reports output that stayed open after the child exited, including inherited stderr.
private struct ChildOutputTimeout: Error, CustomStringConvertible {
    let description: String
}

/// Waits synchronously with an exit deadline. A deadline sends SIGTERM, grants 250 ms,
/// then sends SIGKILL if necessary, and returns only after the child has exited. False
/// means the child missed its original deadline. Exit is read from `isRunning`, not
/// `waitUntilExit`, for the reason `waitForExit` gives.
private func waitForExitSynchronously(_ process: Process, within timeout: TimeInterval) -> Bool {
    let closed = DispatchSemaphore(value: 0)
    process.terminationHandler = { _ in closed.signal() }
    defer { process.terminationHandler = nil }
    if !process.isRunning || closed.wait(timeout: .now() + timeout) == .success {
        // isRunning is false or the termination handler observed exit; wait for isRunning to agree.
        while process.isRunning { usleep(10_000) }
        return true
    }
    if process.isRunning { process.terminate() }
    if process.isRunning, closed.wait(timeout: .now() + .milliseconds(250)) == .timedOut,
       process.isRunning {
        kill(process.processIdentifier, SIGKILL)
    }
    // Exit was observed during SIGTERM grace, or SIGKILL has been sent; wait for the exit.
    while process.isRunning { usleep(10_000) }
    return false
}

// MARK: - Child exit and output deadlines

/// Waits cooperatively so the test's minute-scale time limit can cancel it.
/// A missed deadline sends SIGTERM, grants 250 ms, then sends SIGKILL if needed.
/// False reports a timeout; every path returns only after the child has exited.
///
/// Exit is read from `isRunning`, never `waitUntilExit`: for a Process launched from another
/// thread, Foundation can signal completion through the launching thread's run loop, so
/// `waitUntilExit` on a pool thread can spin forever. `isRunning` turns false only after
/// Foundation has reaped the child and stored its termination status.
func waitForExit(_ process: Process, within timeout: Duration) async throws -> Bool {
    let clock = ContinuousClock()
    let deadline = clock.now.advanced(by: timeout)
    do {
        while process.isRunning, clock.now < deadline {
            try await Task.sleep(for: .milliseconds(10))
        }
        guard process.isRunning else { return true }

        process.terminate()
        // Give SIGTERM a short grace period before resorting to SIGKILL.
        let killDeadline = clock.now.advanced(by: .milliseconds(250))
        while process.isRunning, clock.now < killDeadline {
            try await Task.sleep(for: .milliseconds(10))
        }
        if process.isRunning { kill(process.processIdentifier, SIGKILL) }
        // SIGTERM or SIGKILL ends the child; this waits for its exit, not for a new deadline.
        while process.isRunning {
            try? await Task.sleep(for: .milliseconds(10))
        }
        return false
    } catch {
        if process.isRunning { kill(process.processIdentifier, SIGKILL) }
        // Cancelled, Task.sleep throws at once, so the wait for the killed child's exit blocks.
        while process.isRunning { usleep(10_000) }
        throw error
    }
}

/// A child that cannot finish on its own must miss the short deadline and be reaped.
@Test("The async exit deadline kills and reaps a sleeping child", .timeLimit(.minutes(1)))
func asyncExitDeadlineKillsASleepingChild() async throws {
    let process = Process()
    process.executableURL = URL(fileURLWithPath: "/bin/sleep")
    process.arguments = ["60"]
    try process.run()
    let started = ContinuousClock.now
    let exited = try await waitForExit(process, within: .milliseconds(500))
    #expect(!exited, "the sleeper must miss the deadline, not exit on its own")
    #expect(!process.isRunning)
    #expect(kill(process.processIdentifier, 0) == -1 && errno == ESRCH, "the child must be dead and reaped")
    #expect(started.duration(to: .now) < .seconds(30))
}

/// The synchronous exit guard must terminate a child that never exits on its own.
@Test("The synchronous exit deadline kills and reaps a sleeping child", .timeLimit(.minutes(1)))
func synchronousExitDeadlineKillsASleepingChild() throws {
    let process = Process()
    process.executableURL = URL(fileURLWithPath: "/bin/sleep")
    process.arguments = ["60"]
    try process.run()
    let started = ContinuousClock.now
    let exited = waitForExitSynchronously(process, within: 0.5)
    #expect(!exited, "the sleeper must miss the deadline, not exit on its own")
    #expect(!process.isRunning)
    #expect(kill(process.processIdentifier, 0) == -1 && errno == ESRCH, "the child must be dead and reaped")
    #expect(started.duration(to: .now) < .seconds(30))
}

/// A descendant holding a pipe open must time out collection even after its parent exits.
@Test("Output collection times out when a writer keeps the pipe open", .timeLimit(.minutes(1)))
func childOutputDeadlineRejectsAnOpenPipe() throws {
    let pipe = Pipe()
    let output = ChildOutput(pipe.fileHandleForReading)
    defer { try? pipe.fileHandleForReading.close() }
    defer { try? pipe.fileHandleForWriting.close() }
    let started = ContinuousClock.now
    #expect(throws: ChildOutputTimeout.self) { try output.finish(within: 0.05) }
    #expect(started.duration(to: .now) < .seconds(30))
    // Close the retained writer, then join the collector at EOF so no reader thread survives.
    try pipe.fileHandleForWriting.close()
    #expect(try output.finish().isEmpty)
}

// MARK: - Startup failure tears down the primary

/// Runs the built bridge against scratch stubs, without any installed backend dependency.
@Suite("moot-bridge startup teardown")
struct BridgeStartupFailureTests {

    /// The primary reports its own PID and answers initialize, then blocks reading stdin.
    /// The secondary exits without answering, so startup must fail and reap the primary.
    @Test("A failed secondary start stops the primary and exits non-zero", .timeLimit(.minutes(1)))
    func failedSecondaryStartStopsThePrimaryAndExitsNonzero() async throws {
        let binary = try #require(mootBridgeBinPath,
                                  "moot-bridge is not built; run make test-one DIR=apps/moot-bridge first")
        let scratch = FileManager.default.temporaryDirectory
            .appendingPathComponent("moot-bridge startup-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: scratch, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: scratch) }

        let pidURL = scratch.appendingPathComponent("primary.pid")
        // Arm cleanup before waiting so a hang cannot bypass primary teardown.
        defer {
            if let text = try? String(contentsOf: pidURL, encoding: .utf8),
               let pid = pid_t(text.trimmingCharacters(in: .whitespacesAndNewlines)),
               pid > 0, kill(pid, 0) == 0 {
                kill(pid, SIGKILL)
            }
        }
        let scriptURL = scratch.appendingPathComponent("primary.sh")
        try #"""
        printf '%s\n' "$$" > "$1"
        read -r line
        printf '%s\n' '{"jsonrpc":"2.0","id":0,"result":{}}'
        while read -r line; do :; done
        """#.write(to: scriptURL, atomically: true, encoding: .utf8)
        let verbMap = VerbMap(write: "stub_write", query: "stub_query",
                              constantArgs: [:], resultFormat: .mootText)
        let config = BridgeConfig(
            backendA: BackendConfig(name: "stubA",
                                    command: "/bin/sh '\(scriptURL.path)' '\(pidURL.path)'",
                                    verbMap: verbMap),
            backendB: BackendConfig(name: "stubB", command: "/usr/bin/true", verbMap: verbMap),
            primary: "stubA")
        let configURL = scratch.appendingPathComponent("config.json")
        try JSONEncoder().encode(config).write(to: configURL)
        let stderrURL = scratch.appendingPathComponent("stderr.log")
        FileManager.default.createFile(atPath: stderrURL.path, contents: nil)
        let stderrHandle = try FileHandle(forWritingTo: stderrURL)
        defer { try? stderrHandle.close() }

        let process = Process()
        process.executableURL = URL(fileURLWithPath: binary)
        process.arguments = ["--config", configURL.path]
        // Client stdin is read only after both backends start, so the asserted
        // initialize failure can only come from startup, even with null stdin.
        process.standardInput = FileHandle.nullDevice
        process.standardOutput = FileHandle.nullDevice
        process.standardError = stderrHandle
        try process.run()
        let exited = try await waitForExit(process, within: childHangBound)
        try #require(exited, "bridge hung during startup (\(childHangBound) deadline)")

        let stderr = try String(contentsOf: stderrURL, encoding: .utf8)
        #expect(process.terminationStatus != 0, "startup must fail; stderr:\n\(stderr)")
        #expect(stderr.contains("moot-bridge error:"), "stderr:\n\(stderr)")
        #expect(stderr.contains("backend stubB initialize failed"), "stderr:\n\(stderr)")
        let pidText = try String(contentsOf: pidURL, encoding: .utf8)
            .trimmingCharacters(in: .whitespacesAndNewlines)
        let pid = try #require(pid_t(pidText), "invalid primary PID: \(pidText)")
        try #require(pid > 0, "the stub must record its own positive PID")
        let deadline = ContinuousClock.now.advanced(by: childHangBound)
        var primaryGone = false
        repeat {
            if kill(pid, 0) == -1, errno == ESRCH {
                primaryGone = true
                break
            }
            try await Task.sleep(nanoseconds: 10_000_000)
        } while ContinuousClock.now < deadline
        #expect(primaryGone, "primary PID \(pid) must be gone after failed secondary startup")
    }

    /// The primary is `/usr/bin/true`: it exits without answering `initialize`, so the
    /// primary's handshake fails before the secondary is started. The bridge must exit
    /// non-zero and name stubA in its error. The test above covers the reverse order,
    /// a failed secondary.
    @Test("A failed primary start exits non-zero and names the primary", .timeLimit(.minutes(1)))
    func failedPrimaryStartExitsNonzero() async throws {
        let binary = try #require(mootBridgeBinPath,
                                  "moot-bridge is not built; run make test-one DIR=apps/moot-bridge first")
        let scratch = FileManager.default.temporaryDirectory
            .appendingPathComponent("moot-bridge startup-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: scratch, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: scratch) }

        let verbMap = VerbMap(write: "stub_write", query: "stub_query",
                              constantArgs: [:], resultFormat: .mootText)
        let config = BridgeConfig(
            backendA: BackendConfig(name: "stubA", command: "/usr/bin/true", verbMap: verbMap),
            backendB: BackendConfig(name: "stubB", command: "/usr/bin/true", verbMap: verbMap),
            primary: "stubA")
        let configURL = scratch.appendingPathComponent("config.json")
        try JSONEncoder().encode(config).write(to: configURL)
        let stderrURL = scratch.appendingPathComponent("stderr.log")
        FileManager.default.createFile(atPath: stderrURL.path, contents: nil)
        let stderrHandle = try FileHandle(forWritingTo: stderrURL)
        defer { try? stderrHandle.close() }

        let process = Process()
        process.executableURL = URL(fileURLWithPath: binary)
        process.arguments = ["--config", configURL.path]
        // Client stdin is read only after both backends start, so the asserted
        // initialize failure can only come from startup, even with null stdin.
        process.standardInput = FileHandle.nullDevice
        process.standardOutput = FileHandle.nullDevice
        process.standardError = stderrHandle
        try process.run()
        let exited = try await waitForExit(process, within: childHangBound)
        try #require(exited, "bridge hung during startup (\(childHangBound) deadline)")

        let stderr = try String(contentsOf: stderrURL, encoding: .utf8)
        #expect(process.terminationStatus != 0, "startup must fail; stderr:\n\(stderr)")
        #expect(stderr.contains("moot-bridge error:"), "stderr:\n\(stderr)")
        #expect(stderr.contains("backend stubA initialize failed"), "stderr:\n\(stderr)")
    }
}

// MARK: - The run leaves the stats monitoring flag off

/// The bridge turns the stats store's monitoring flag on for its own run
/// (`installStatsStore`) and must turn it off again before it exits. Its backends are
/// `/usr/bin/awk` stubs, so it runs wherever the moot-bridge binary is built.
@Suite("moot-bridge stats store flag")
struct BridgeStatsFlagTests {

    /// Two stub backends, a `--stats-store`, and stdin closed straight away. The run
    /// reaches EOF, writes its final snapshot, and exits. Afterwards the store's flag
    /// must be off and the final snapshot must be in the store.
    ///
    /// The bounded exit helper polls cooperatively; store inspection starts only after
    /// process exit, so it observes the final snapshot rather than an arbitrary delay.
    @Test("After a run, the monitoring flag is off and the final snapshot is stored", .timeLimit(.minutes(1)))
    func runLeavesMonitoringOffAndStoresTheFinalSnapshot() async throws {
        let binary = try #require(mootBridgeBinPath,
                                  "moot-bridge is not built; run make test-one DIR=apps/moot-bridge first")
        // The stub command in `config(stubScript:)` quotes this path, because the
        // bridge splits backend commands shell-style.
        let scratch = FileManager.default.temporaryDirectory
            .appendingPathComponent("moot-bridge-acc-flag-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: scratch, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: scratch) }

        let stubScript = scratch.appendingPathComponent("stub.awk")
        try Self.stubProgram.write(to: stubScript, atomically: true, encoding: .utf8)
        let statsURL = scratch.appendingPathComponent("stats.sqlite")
        let configURL = scratch.appendingPathComponent("config.json")
        try Self.config(stubScript: stubScript.path)
            .write(to: configURL, atomically: true, encoding: .utf8)
        let stderrURL = scratch.appendingPathComponent("stderr.log")
        FileManager.default.createFile(atPath: stderrURL.path, contents: nil)

        let process = Process()
        process.executableURL = URL(fileURLWithPath: binary)
        process.arguments = ["--config", configURL.path, "--stats-store", statsURL.path]
        let stdin = Pipe()
        process.standardInput = stdin
        process.standardOutput = FileHandle.nullDevice
        process.standardError = try FileHandle(forWritingTo: stderrURL)
        try process.run()

        // Closing stdin is the client going away. The run loop sees EOF, the bridge
        // writes its final snapshot, drains the sink, closes the store, and exits.
        try stdin.fileHandleForWriting.close()
        let exited = try await waitForExit(process, within: childHangBound)
        try #require(exited, "bridge did not exit within \(childHangBound) while storing its final stats; it was terminated")

        let stderr = (try? String(contentsOf: stderrURL, encoding: .utf8)) ?? ""
        #expect(process.terminationStatus == 0,
                "moot-bridge exited \(process.terminationStatus); stderr:\n\(stderr)")

        let store = try StatsStore(url: statsURL)
        try await store.open()
        let monitoring = try await store.isMonitoringEnabled()
        let rows = try await store.queryMetrics(dropboxID: "moot-bridge")
        await store.close()

        #expect(monitoring == false, "the run must leave the store's monitoring flag off")
        #expect(rows.contains { $0.name == "bridge.secondary_failures" },
                "the final snapshot must be in the store under dropbox moot-bridge")
    }

    /// The bridge config for the run: two awk stubs, with stubA as primary.
    /// The script path is single-quoted, because the bridge splits backend commands
    /// shell-style and single quotes keep the path one word.
    private static func config(stubScript: String) -> String {
        """
        {
          "backendA": {
            "name": "stubA",
            "command": "/usr/bin/awk -f '\(stubScript)'",
            "verbMap": {
              "write": "stub_write",
              "query": "stub_query",
              "constantArgs": {},
              "resultFormat": { "kind": "mootText" }
            }
          },
          "backendB": {
            "name": "stubB",
            "command": "/usr/bin/awk -f '\(stubScript)'",
            "verbMap": {
              "write": "stub_write",
              "query": "stub_query",
              "constantArgs": {},
              "resultFormat": { "kind": "mootText" }
            }
          },
          "primary": "stubA"
        }
        """
    }

    /// Answers every line that carries a numeric id with an empty tool list, so the
    /// bridge's startup handshake completes. Lines with no id are notifications and get
    /// no reply. `fflush()` runs after each line, because awk otherwise block-buffers
    /// its reply and the bridge waits forever for it.
    private static let stubProgram = #"""
    {
        if (match($0, /"id"[ ]*:[ ]*[0-9]+/)) {
            id_text = substr($0, RSTART, RLENGTH)
            sub(/^"id"[ ]*:[ ]*/, "", id_text)
            printf "{\"jsonrpc\":\"2.0\",\"id\":%s,\"result\":{\"tools\":[]}}\n", id_text
        }
        fflush()
    }
    """#
}
