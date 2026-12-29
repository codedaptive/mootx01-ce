import Darwin
import Foundation
import Testing
@testable import moot_bridge

// RegularFileFrameRSSValidationTests.swift — the bridge's memory on a regular-file client frame far
// over the 4 MiB cap (SPEC § 5 B-13).
//
// A validation test: it runs the built bridge under time(1) on a stdin file whose first line is
// 64 MiB, followed by one small request line, and compares the process's maximum resident set size with a 32 MiB target. A measurement against a
// target is not a unit test, so this target sits in the validation group: the manifest declares it
// only when GROUP=validation (moot-test exports GROUP for group runs and unsets it for unit), so a
// unit run does not compile it. The
// unit twin, BridgeFrameCapTests.regularFileClientFrameIsRefusedWithBoundedMemoryAndSessionContinues,
// checks the refusal and next-line recovery with a file as stdin and measures nothing.
//
// Swift only: the Rust twin in rust/tests/frame_cap.rs checks refusal and recovery and measures no
// RSS.
//
// Run it with: make test-one DIR=apps/moot-bridge GROUP=validation
//
// This target cannot see the unit target's helpers, so it carries private copies of the ones it
// uses: the stub backend and frame helpers from BridgeFrameCapTests.swift, and the binary lookup and
// exit wait from BridgeAcceptanceTests.swift.

/// A per-wait hang bound intended never to be reached by a correct wait, even under heavy load.
/// The test's own `.timeLimit` remains the outer guard.
private let childHangBound: Duration = .seconds(45)

/// Locates the built moot-bridge binary beside the running moot-bridgeValidationTests.xctest
/// bundle first, so the executable belongs to the active Xcode test build.
/// Match this package's bundle in `Bundle.allBundles`, not `Bundle.main`.
///
/// Without a bundle-adjacent executable, choose the newest modification date
/// among this package's .build/debug and .build/release executables; ties pick
/// debug. These `#filePath`-anchored products support other runners without
/// searching PATH or machine-specific locations. Returns nil if none is usable.
private func bridgeBinaryPath() -> String? {
    if let testBundle = Bundle.allBundles.first(where: {
        $0.bundleURL.lastPathComponent == "moot-bridgeValidationTests.xctest"
    }) {
        let candidate = testBundle.bundleURL.deletingLastPathComponent()
            .appendingPathComponent("moot-bridge").path
        if FileManager.default.isExecutableFile(atPath: candidate) {
            return candidate
        }
    }
    let pkgRoot = URL(fileURLWithPath: #filePath)
        .deletingLastPathComponent()   // moot-bridgeValidationTests/
        .deletingLastPathComponent()   // Validation/
        .deletingLastPathComponent()   // Tests/
        .deletingLastPathComponent()   // package root
    return newestExecutable(among: ["debug", "release"].map { config in
        pkgRoot.appendingPathComponent(".build/\(config)/moot-bridge").path
    })
}

/// Chooses the newest executable with readable modification metadata. Equal dates
/// choose the lexicographically smaller path, so debug wins a debug/release tie
/// regardless of candidate order.
private func newestExecutable(among candidates: [String]) -> String? {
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

/// Waits cooperatively so the test's minute-scale time limit can cancel it.
/// A missed deadline sends SIGTERM, grants 250 ms, then sends SIGKILL if needed.
/// False reports a timeout; every path returns only after the child has exited.
///
/// Exit is read from `isRunning`, never `waitUntilExit`: for a Process launched from another
/// thread, Foundation can signal completion through the launching thread's run loop, so
/// `waitUntilExit` on a pool thread can spin forever. `isRunning` turns false only after
/// Foundation has reaped the child and stored its termination status.
private func waitForExit(_ process: Process, within timeout: Duration) async throws -> Bool {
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

@Suite("Frame cap validation: regular-file client frame memory")
struct RegularFileFrameRSSValidationTests {

    // MARK: - Stub program

    /// The stub backend, as an awk program. It counts the frames it receives, logs each frame's
    /// byte length, and answers every frame that has an id. Its environment:
    ///
    ///   - `MOOT_CAP_LOG`: the file that receives one line per frame received, its byte length.
    ///   - `MOOT_CAP_BIG_FRAME`: the frame number (the handshake is frame 1) answered with the big
    ///     reply. 0 means none.
    ///   - `MOOT_CAP_BIG_LENGTH`: the byte length of that big reply, before its newline.
    ///
    /// A reply copies the request's id token as the client wrote it, so a string id and a numeric
    /// id both come back unchanged. `log` is an awk builtin, so the log path is `log_path`.
    /// `fflush()` runs after every reply: the bridge waits for the reply line, and awk would
    /// otherwise hold it in its buffer.
    private static let stubProgram = #"""
    # frame-cap-stub.awk: the stub backend for RegularFileFrameRSSValidationTests.swift.
    # A frame with no "id" is a notification, and gets no reply.

    function raw_id(line,    at, rest, end) {
        at = index(line, "\"id\":")
        if (at == 0) return ""
        rest = substr(line, at + 5)
        if (substr(rest, 1, 1) == "\"") {
            end = index(substr(rest, 2), "\"")
            return substr(rest, 1, end + 1)
        }
        match(rest, /^-?[0-9]+/)
        return substr(rest, 1, RLENGTH)
    }

    function small_reply(token) {
        printf "{\"jsonrpc\":\"2.0\",\"id\":%s,\"result\":{\"content\":[{\"type\":\"text\",\"text\":\"filed memory 123e4567-e89b-12d3-a456-426614174000\"}],\"protocolVersion\":\"2024-11-05\",\"capabilities\":{},\"serverInfo\":{\"name\":\"stub\",\"version\":\"0\"}}}\n", token
        fflush()
    }

    # The big reply has the same shape, with its text padded so the whole line is big_len bytes.
    # The pad comes from a child process (head | tr), so awk never builds a 16 MiB string.
    function big_reply(token,    prefix, suffix, pad) {
        prefix = "{\"jsonrpc\":\"2.0\",\"id\":" token ",\"result\":{\"content\":[{\"type\":\"text\",\"text\":\"filed memory 123e4567-e89b-12d3-a456-426614174000 "
        suffix = "\"}],\"protocolVersion\":\"2024-11-05\",\"capabilities\":{},\"serverInfo\":{\"name\":\"stub\",\"version\":\"0\"}}}"
        pad = big_len - length(prefix) - length(suffix)
        printf "%s", prefix
        fflush()
        system("head -c " pad " /dev/zero | tr '\\000' a")
        printf "%s\n", suffix
        fflush()
    }

    BEGIN {
        log_path = ENVIRON["MOOT_CAP_LOG"]
        big_frame = ENVIRON["MOOT_CAP_BIG_FRAME"] + 0
        big_len = ENVIRON["MOOT_CAP_BIG_LENGTH"] + 0
        frames = 0
    }

    {
        frames++
        printf "%d\n", length($0) >> log_path
        close(log_path)
        token = raw_id($0)
        if (token == "") next
        if (big_frame > 0 && frames == big_frame) {
            big_reply(token)
        } else {
            small_reply(token)
        }
    }
    """#

    // MARK: - Configuration

    /// The primary's verb map: writes are `moot_file_memory`, reads are `moot_recall`.
    private static let primaryVerbMap = VerbMap(
        write: "moot_file_memory",
        query: "moot_recall",
        constantArgs: ["location": "mirror"],
        resultFormat: .mootText)

    /// The secondary's verb map. Its mirrored write is `mempalace_add_drawer`, and its
    /// confirmation is mootText, so a reply that carries `filed memory <UUID>` confirms a write.
    private static let secondaryVerbMap = VerbMap(
        write: "mempalace_add_drawer",
        query: "mempalace_search",
        constantArgs: ["wing": "bridge", "room": "mirror"],
        resultFormat: .mootText)

    // MARK: - Frames and replies

    /// The fixed `id` of a reply to a write, as the stub copies it. The uuid is the one the
    /// mootText confirmation parses.
    private static let uuid = "123e4567-e89b-12d3-a456-426614174000"

    /// The tail every stub reply shares. It is also a valid initialize result, so the same reply
    /// can answer the handshake.
    private static let replyTail =
        "\"}],\"protocolVersion\":\"2024-11-05\",\"capabilities\":{},\"serverInfo\":{\"name\":\"stub\",\"version\":\"0\"}}}"

    /// A JSON string literal for a plain id, quotes included, as it appears on the wire.
    private static func jsonString(_ text: String) -> String { "\"\(text)\"" }

    /// The reply head, up to the end of the confirmation text. The raw id is copied as written.
    private static func replyHead(_ rawID: String) -> String {
        "{\"jsonrpc\":\"2.0\",\"id\":\(rawID),\"result\":{\"content\":[{\"type\":\"text\",\"text\":\"filed memory \(uuid)"
    }

    /// The reply the stub gives to a frame that is not the big one, as the exact bytes of its
    /// line, without the newline.
    private static func smallReply(rawID: String) -> [UInt8] {
        Array((replyHead(rawID) + replyTail).utf8)
    }

    /// A small `tools/call` of the primary's query tool.
    private static func smallRequest(id: String) -> [UInt8] {
        Array("{\"jsonrpc\":\"2.0\",\"id\":\(jsonString(id)),\"method\":\"tools/call\",\"params\":{\"name\":\"moot_recall\",\"arguments\":{\"query\":\"again\"}}}".utf8)
    }

    // MARK: - Line inspection

    /// The top-level object of a line small enough to parse. Lines of 4 KiB and more are not
    /// parsed: a reply that large is not one of the two small lines this test expects.
    private static func object(_ line: [UInt8]) -> [String: Any]? {
        guard line.count < 4_096 else { return nil }
        return (try? JSONSerialization.jsonObject(with: Data(line))) as? [String: Any]
    }

    /// Splits the client output into its lines, without the newline. A final line with no
    /// newline is kept, so a truncated reply still shows up.
    private static func splitLines(_ bytes: [UInt8]) -> [[UInt8]] {
        bytes.withUnsafeBufferPointer { buffer in
            guard let base = buffer.baseAddress else { return [] }
            var lines: [[UInt8]] = []
            var start = 0
            while start < buffer.count {
                let end = memchr(base.advanced(by: start), 0x0A, buffer.count - start)
                    .map { UnsafeRawPointer(base).distance(to: UnsafeRawPointer($0)) } ?? buffer.count
                lines.append(Array(bytes[start..<end]))
                start = end + 1
            }
            return lines
        }
    }

    /// The byte length of each frame a stub logged, in order. The log holds one length per line.
    private static func frameLengths(_ log: URL) -> [Int] {
        guard let text = try? String(contentsOf: log, encoding: .utf8) else { return [] }
        return text.split(separator: "\n").compactMap { Int($0) }
    }

    // MARK: - Session rig

    /// The launch command for one stub: its log path and its big-reply settings as env-var
    /// prefixes, then `awk -f <script>`. Paths are double-quoted, as the mirror tests quote them.
    private static func stubCommand(_ spec: CapStubSpec, log: URL, script: URL) -> String {
        "MOOT_CAP_LOG=\"\(log.path)\" MOOT_CAP_BIG_FRAME=\(spec.bigFrame) MOOT_CAP_BIG_LENGTH=\(spec.bigLength) /usr/bin/awk -f \"\(script.path)\""
    }

    private static func makeScratchDirectory() throws -> URL {
        let directory = FileManager.default.temporaryDirectory
            .appendingPathComponent("moot-cap-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        return directory
    }

    private static func writeStubProgram(into directory: URL) throws -> URL {
        let script = directory.appendingPathComponent("frame-cap-stub.awk")
        try stubProgram.write(to: script, atomically: false, encoding: .utf8)
        return script
    }

    // MARK: - Regular-file stdin memory

    /// A regular-file stdin must be drained in small chunks, even when its first line is
    /// much larger than the cap. time(1) measures the bridge process, not this test runner.
    @Test("A 64 MiB regular-file client frame is refused with bounded RSS and next-line recovery",
          .timeLimit(.minutes(1)))
    func regularFileClientFrameOver64MiBStaysUnderTheRSSBound() async throws {
        let binary = try #require(bridgeBinaryPath(), "the moot-bridge executable must be built")
        let scratch = try Self.makeScratchDirectory()
        defer { try? FileManager.default.removeItem(at: scratch) }
        let script = try Self.writeStubProgram(into: scratch)
        let primaryLog = scratch.appendingPathComponent("primary.log")
        let config = BridgeConfig(
            backendA: BackendConfig(
                name: "alpha",
                command: Self.stubCommand(CapStubSpec(name: "alpha", bigFrame: 0, bigLength: 0),
                                          log: primaryLog, script: script),
                verbMap: Self.primaryVerbMap),
            backendB: BackendConfig(
                name: "beta",
                command: Self.stubCommand(CapStubSpec(name: "beta", bigFrame: 0, bigLength: 0),
                                          log: scratch.appendingPathComponent("secondary.log"), script: script),
                verbMap: Self.secondaryVerbMap),
            primary: "alpha")
        let configURL = scratch.appendingPathComponent("config.json")
        try JSONEncoder().encode(config).write(to: configURL)

        let inputURL = scratch.appendingPathComponent("stdin.jsonl")
        FileManager.default.createFile(atPath: inputURL.path, contents: nil)
        let inputWriter = try FileHandle(forWritingTo: inputURL)
        let oversizedLength = 64 * 1_024 * 1_024
        let chunk = Data(repeating: 0x78, count: 64 * 1_024)
        for _ in 0..<(oversizedLength / chunk.count) { try inputWriter.write(contentsOf: chunk) }
        let next = Self.smallRequest(id: "after-file")
        try inputWriter.write(contentsOf: Data([0x0A] + next + [0x0A]))
        try inputWriter.close()
        let input = try FileHandle(forReadingFrom: inputURL)
        defer { try? input.close() }

        let outputURL = scratch.appendingPathComponent("stdout.jsonl")
        let timingURL = scratch.appendingPathComponent("time.log")
        FileManager.default.createFile(atPath: outputURL.path, contents: nil)
        FileManager.default.createFile(atPath: timingURL.path, contents: nil)
        let output = try FileHandle(forWritingTo: outputURL)
        let timing = try FileHandle(forWritingTo: timingURL)
        defer { try? output.close(); try? timing.close() }
        let pidURL = scratch.appendingPathComponent("bridge.pid")
        // time(1) owns a child. Record that child's PID before exec so timeout cleanup
        // terminates both processes. RSS is still the executable's high-water mark:
        // exec replaces this small shell with the bridge executable.
        defer {
            if let text = try? String(contentsOf: pidURL, encoding: .utf8),
               let pid = pid_t(text.trimmingCharacters(in: .whitespacesAndNewlines)),
               pid > 0, kill(pid, 0) == 0 {
                kill(pid, SIGKILL)
            }
        }
        let process = Process()
        process.executableURL = URL(fileURLWithPath: "/usr/bin/time")
        process.arguments = ["-l", "/bin/sh", "-c", "printf '%s\\n' \"$$\" > \"$1\"; shift; exec \"$@\"",
                             "bridge-rss", pidURL.path, binary, "--config", configURL.path]
        // This is a FileHandle for a regular file, deliberately not a pipe or copied Data.
        process.standardInput = input
        process.standardOutput = output
        process.standardError = timing
        try process.run()
        let exited = try await waitForExit(process, within: childHangBound)
        try #require(exited, "bridge with regular-file stdin hung (\(childHangBound) deadline)")
        let measurements = try String(contentsOf: timingURL, encoding: .utf8)
        #expect(process.terminationStatus == 0, "timed bridge failed: \(measurements)")

        let lines = Self.splitLines(Array(try Data(contentsOf: outputURL)))
        #expect(lines.count == 2, "expected a cap refusal and the next reply")
        let refusal = lines.first.flatMap { Self.object($0) }
        let error = refusal?["error"] as? [String: Any]
        #expect(refusal?["id"] is NSNull)
        #expect(error?["code"] as? Int == -32700)
        #expect(error?["message"] as? String == "client frame exceeds 4 MiB")
        #expect(lines.last == Self.smallReply(rawID: Self.jsonString("after-file")))
        #expect(Self.frameLengths(primaryLog).count == 2, "only the handshake and next request may reach the primary")

        let rssLine = try #require(measurements.split(separator: "\n").first {
            $0.contains("maximum resident set size")
        }, "time -l did not report maximum RSS: \(measurements)")
        let rssToken = try #require(rssLine.split(whereSeparator: { $0.isWhitespace }).first)
        let rss = try #require(Int(rssToken), "invalid maximum RSS: \(rssLine)")
        // Darwin time -l reports bytes. 32 MiB leaves room for the runtime and the 4 MiB
        // frame buffer, but cannot hide a whole-file allocation for this 64 MiB input.
        let rssLimit = 32 * 1_024 * 1_024
        print("regular-file frame cap RSS: \(rss) bytes; limit \(rssLimit); input \(oversizedLength) bytes")
        #expect(rss < rssLimit, "regular-file stdin allocated too much memory: \(rss) bytes (limit \(rssLimit))")
    }
}

/// One stub backend: its config name, and the frame that gets the big reply.
private struct CapStubSpec: Sendable {
    let name: String
    /// The frame number answered with a reply of `bigLength` bytes. The handshake is frame 1.
    /// 0 means no big reply.
    let bigFrame: Int
    /// The byte length of that big reply, before its newline.
    let bigLength: Int
}
