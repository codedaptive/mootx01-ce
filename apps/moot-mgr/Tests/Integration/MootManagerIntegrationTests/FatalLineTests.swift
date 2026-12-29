// Test file over 150 lines: one suite, kept whole (small-files rule 4 allows tests to 300).
// FatalLineTests.swift
//
// The fatal line moot-mgr prints when it stops on an error:
//     "moot-mgr: <context>: <detail with every known private path replaced by [private-path]>"
// `FatalLine.redactKnownPaths` replaces known strings only: for each path and each
// of its ancestors (never "", a bare separator or a drive root such as "C:"), the
// text itself, its String(reflecting:) escape applied one to three times (outer
// quotes dropped), its percent-encoded file-URL form, and its last component in
// “ ” quotes. No regex and no guessing at path shapes.
//
// This file holds the entry-point vectors, which start a real host, open a real
// store or spawn the executable: T7, T7b and T14. The pure redaction vectors (T1
// to T6, T9 to T12 and the file-URL vector) are in the unit target's
// FatalLineTests.swift. T7's name is its Rust twin's name in camel case (R-14);
// T7b is Swift only.
//
// T14 spawns the built moot-mgr executable, the shipping entry point, on a one-shot
// command. It is Swift's gate on the executable's wiring, as Rust's T8 is the
// Rust binary's; it uses a one-shot command rather than `serve` because the Swift
// `serve` reads the real Keychain.
//
// T7 drives a real failed `ResidentHost.start`, using the fixture of gate g3 in
// NewEstatePostureStartTests.swift (plaintext default estate, a 5-byte key item the
// store refuses to read), over an estates directory whose path has spaces. The
// host comes from `makeTestHost`, so its custody reads the in-memory items the
// test plants the shared `malformedKeyBytes` in. T7 builds its own host config
// here, `fatalHostConfig`.

#if canImport(Security)
import Testing
import Foundation
@testable import MootManager
@testable import MootManagerTestSupport
@_spi(Testing) import GeniusLocusKit
import PersistenceKitSQLite
import PersistenceKitSQLiteTestSupport

@Suite("FatalLineTests")
struct FatalLineTests {

    // MARK: - T7 (entry point)

    /// T7. A real resident-host start over an estates directory whose path has spaces
    /// fails at the key step on the 5-byte in-memory item (gate g3's fixture). The
    /// error names the estates path. The fatal line built from it and the config's
    /// private paths carries the key store's wrong-length reason and a redaction
    /// marker, but no space-separated segment of the estates path or scratch root.
    @Test("T7: a failed host start's fatal line names no segment of the estates path")
    func fatalLineT7FailedHostStartRedactsEstatesPath() async throws {
        // The scratch directory has no spaces; the estates directory beneath it does.
        // Its words are chosen so none also appears in the line's fixed prefix or context.
        let scratch = FileManager.default.temporaryDirectory
            .appendingPathComponent("fatal-line-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: scratch, withIntermediateDirectories: true)
        let estates = scratch.appendingPathComponent("Quill Harbor Vault", isDirectory: true)
        let service = testEstateKeyService(for: scratch)
        let items = InMemoryDatabaseKeyStore.Items()
        defer { try? FileManager.default.removeItem(at: scratch) }

        try await EstateCatalog.$scopedConfigurationDirectory.withValue(scratch) {
            // A plaintext default estate: the start only reads the key, never creates one.
            try writeDefaultCatalog(encryption: .plaintext)
            InMemoryDatabaseKeyStore(
                service: service, estateURL: EstateKeyCustody.keyDirectory(for: estates), items: items)
                .plantItem(malformedKeyBytes)

            let config = fatalHostConfig(scratch: scratch, estates: estates, service: service)
            let host = makeTestHost(
                config: config,
                items: items,
                startInstant: Date(timeIntervalSince1970: 1000),
                clock: { Date(timeIntervalSince1970: 2000) })
            var thrown: Error?
            do {
                try await host.start()
            } catch {
                thrown = error
            }
            await host.stop()
            let error = try #require(thrown, "the start over an unreadable key must fail")

            let detail = String(describing: error)
            let segments = estates.path.split(separator: " ").map(String.init)
            #expect(segments.count > 1, "the estates path must contain spaces")
            #expect(segments.contains { detail.contains($0) },
                    "the raw error must name the estates path to prove redaction: \(detail)")
            let line = FatalLine.line(
                context: "cannot start resident host",
                detail: detail,
                paths: config.privatePaths)
            #expect(line.hasPrefix("moot-mgr: cannot start resident host: "))
            #expect(line.contains(malformedItemReason),
                    "the line must carry the key step's reason: \(line)")
            #expect(line.contains(FatalLine.redactedPath), "the estates path must be redacted: \(line)")
            for segment in segments + scratch.path.split(separator: " ").map(String.init) {
                #expect(!line.contains(segment), "segment \(segment) survived: \(line)")
            }
        }
    }

    // MARK: - T7b (entry point, an error that names the path)

    /// T7b. The manager's store sits under a regular file, so `MootManager.start()`
    /// fails creating the store's directory with a Foundation error that names the
    /// path. The raw description carries a segment of the path, but the fatal line
    /// built from it with the config's private paths carries none.
    @Test("T7b: a failed store open's fatal line names no segment of the store path")
    func fatalLineT7bFailedStoreOpenLineNamesNoStoreSegment() async throws {
        let scratch = FileManager.default.temporaryDirectory
            .appendingPathComponent("fatal-line-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: scratch, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: scratch) }
        // A regular file where the store's directory tree must go.
        let blocker = scratch.appendingPathComponent("Quill Harbor Vault", isDirectory: false)
        try Data("not a directory".utf8).write(to: blocker)
        let storeURL = blocker
            .appendingPathComponent("Lantern Moss Ledger", isDirectory: true)
            .appendingPathComponent("stats.sqlite", isDirectory: false)
        let config = ManagerConfig(storeURL: storeURL)
        let manager = MootManager(config: config)

        var thrown: Error?
        do {
            try await manager.start()
        } catch {
            thrown = error
        }
        await manager.stop()
        let error = try #require(thrown, "a store under a regular file must fail to open")

        let detail = String(describing: error)
        let segments = storeURL.path.split(separator: " ").map(String.init)
        #expect(segments.count > 1, "the store path must contain spaces")
        #expect(segments.contains { detail.contains($0) },
                "the raw error must name the path for this test to prove redaction: \(detail)")

        let line = FatalLine.line(context: "cannot open store", detail: detail, paths: config.privatePaths)
        #expect(line.hasPrefix("moot-mgr: cannot open store: "))
        for segment in segments {
            #expect(!line.contains(segment), "segment \(segment) survived: \(line)")
        }
    }

    // MARK: - T14 (the shipping executable)

    /// T14. The built `moot-mgr` executable, run on the one-shot `status` command
    /// with its home (and so its store, under
    /// `<home>/Library/Application Support/<product>/moot-mgr/`) beneath a regular
    /// file whose name has spaces. Opening the store fails creating its directory;
    /// the process exits 1 with one fatal line, in the "cannot open store" context,
    /// that names no space-separated segment of the store path. This drives
    /// `MootMgrMain` itself, so it fails if the entry point prints the raw error.
    @Test("T14: the executable's one-shot fatal line is redacted")
    func fatalLineT14ExecutableOneShotLineRedacted() throws {
        let executable = try #require(mootMgrExecutablePath(),
            "moot-mgr not found beside the test bundle or in .build/{debug,release}; checked \(mootMgrExecutableCandidates())")

        // Symlinks resolved, so the path the child is given is the path it reports.
        let scratch = URL(fileURLWithPath: NSTemporaryDirectory(), isDirectory: true)
            .resolvingSymlinksInPath()
            .appendingPathComponent("fatal-exe-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: scratch, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: scratch) }
        // The home is a regular file, so no directory can be created beneath it.
        let home = scratch.appendingPathComponent("Quill Harbor Vault", isDirectory: false)
        try Data("not a directory".utf8).write(to: home)
        let storePath = home
            .appendingPathComponent("Library", isDirectory: true)
            .appendingPathComponent("Application Support", isDirectory: true)
            .appendingPathComponent(EstateCatalog.productIdentifier, isDirectory: true)
            .appendingPathComponent("moot-mgr", isDirectory: true)
            .appendingPathComponent("stats.sqlite", isDirectory: false)
            .path

        let process = Process()
        process.executableURL = URL(fileURLWithPath: executable)
        process.arguments = ["status"]
        // A minimal environment: NSHomeDirectory() ignores HOME on macOS and reads
        // CFFIXED_USER_HOME, so both point at the blocked home. No
        // APP_SANDBOX_CONTAINER_ID, so the process takes the unsandboxed home, and
        // no OS_ACTIVITY_DT_MODE, so no log line is mirrored to stderr.
        process.environment = [
            "HOME": home.path,
            "CFFIXED_USER_HOME": home.path,
            "PATH": "/usr/bin:/bin",
            "TMPDIR": scratch.path,
        ]
        let stderrPipe = Pipe()
        let stdoutPipe = Pipe()
        process.standardError = stderrPipe
        process.standardOutput = stdoutPipe
        try process.run()
        // A one-shot status that fails on its store returns at once; a hung child
        // is ended so the test fails on its exit status instead of hanging.
        DispatchQueue.global().asyncAfter(deadline: .now() + 30) {
            if process.isRunning { process.terminate() }
        }
        let stderrData = stderrPipe.fileHandleForReading.readDataToEndOfFile()
        _ = stdoutPipe.fileHandleForReading.readDataToEndOfFile()
        process.waitUntilExit()
        let stderrText = String(decoding: stderrData, as: UTF8.self)

        #expect(process.terminationReason == .exit, "stderr: \(stderrText)")
        #expect(process.terminationStatus == 1, "stderr: \(stderrText)")
        #expect(stderrText.hasPrefix("moot-mgr: cannot open store: "), "stderr: \(stderrText)")
        #expect(stderrText.contains(FatalLine.redactedPath), "stderr: \(stderrText)")
        let segments = storePath.split(separator: " ").map(String.init)
        #expect(segments.count > 1, "the store path must contain spaces")
        for segment in segments {
            #expect(!stderrText.contains(segment), "segment \(segment) survived: \(stderrText)")
        }
    }
}

// MARK: - T14 support (locating the built executable)

/// Where the built `moot-mgr` may be, in order: beside each loaded `.xctest`
/// bundle (the xcodebuild scheme `make` runs builds every target into the one
/// products directory, and `swift test` puts the executable beside its
/// `moot-mgrPackageTests.xctest`), then this package's `.build/debug` and
/// `.build/release` products.
private func mootMgrExecutableCandidates() -> [String] {
    let besideBundles = Bundle.allBundles
        .filter { $0.bundleURL.pathExtension == "xctest" }
        .map { $0.bundleURL.deletingLastPathComponent().appendingPathComponent("moot-mgr").path }
    let packageRoot = URL(fileURLWithPath: #filePath)
        .deletingLastPathComponent()   // MootManagerIntegrationTests/
        .deletingLastPathComponent()   // Integration/
        .deletingLastPathComponent()   // Tests/
        .deletingLastPathComponent()   // package root
    let buildProducts = ["debug", "release"].map {
        packageRoot.appendingPathComponent(".build/\($0)/moot-mgr").path
    }
    return besideBundles + buildProducts
}

/// The first candidate that is an executable file, or `nil` when none is.
private func mootMgrExecutablePath() -> String? {
    mootMgrExecutableCandidates().first { FileManager.default.isExecutableFile(atPath: $0) }
}

// MARK: - T7 fixtures (from gate g3, NewEstatePostureStartTests.swift)

/// Thirty-two characters, clearing the 16-character minimum for a control token.
private let fatalLineToken = "0123456789abcdef0123456789abcdef"

/// A resident-host configuration on the test's paths: loopback port assigned by the
/// OS, control socket under /tmp (a socket path is limited to 104 bytes), the given
/// estates directory and key service, posture from the default estate.
private func fatalHostConfig(scratch: URL, estates: URL, service: String) -> ResidentHostConfig {
    let base = ResidentHostConfig.fromEnvironment([:], configurationDirectory: scratch)
    let suffix = UUID().uuidString.prefix(8).lowercased()
    return ResidentHostConfig(
        manager: base.manager,
        httpPort: 0,
        controlToken: fatalLineToken,
        controlSocketPath: "/tmp/mm-fl-\(suffix).sock",
        estatesDirectory: estates,
        httpPortExplicit: true,
        portFileURL: nil,
        httpMaxConnections: nil,
        daemonBase: nil,
        estateKeyService: service,
        postureSource: .defaultEstate)
}
#endif
