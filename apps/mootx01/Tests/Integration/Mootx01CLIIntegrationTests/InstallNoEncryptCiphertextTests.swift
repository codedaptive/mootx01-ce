// InstallNoEncryptCiphertextTests.swift
//
// `mootx01 install --no-encrypt` against an existing default estate whose
// database path cannot be read. The classifier reports such a path as
// ciphertext, but it read nothing to say so, so the line must say the estate
// cannot be checked, not that it is ENCRYPTED. A file whose first 16 bytes
// read and are not the plaintext magic is real ciphertext and keeps the
// ENCRYPTED line. The Rust port's twin is
// apps/mootx01/rust/tests/install_no_encrypt_posture.rs.
//
// The estate under test is the catalog's default estate, the one `install`
// reads as active. `db create` cannot make it: the catalog seeds `default`, and
// `db create` refuses a name that is already registered. So the first install
// creates the default estate's manifest (the product's own write), and each
// test then changes the database path and installs again.
//
// `install` goes on past the posture line to the required-model step, which
// may fetch over the network. Each run is therefore stopped once its line is on
// stdout, and the estate manifest is compared before and after.

#if os(macOS)
import Foundation
import GeniusLocusKit
import MootProductIdentity
import Mootx01TestSupport
import Testing

/// The posture line for an estate whose bytes were read and are ciphertext.
private let encryptedLine =
    "Estate encryption: the existing estate is already ENCRYPTED; --no-encrypt does not decrypt it and was ignored."

/// The posture line for an estate whose bytes cannot be read, so it cannot be
/// checked. Nothing was written, which is why the line says so.
private let unreadableLine =
    "Estate encryption: the existing estate cannot be checked; --no-encrypt was ignored and nothing was changed."

/// The prefix every posture line shares.
private let posturePrefix = "Estate encryption: the existing estate"

/// The line the first install prints once it has recorded the plaintext choice.
private let disabledPrefix = "Estate encryption: DISABLED"

/// How long one install run may take to print the line it is waited for.
private let runDeadline: TimeInterval = 60

private final class InstallNoEncryptBundleMarker {}

private struct SetupFailure: Error, CustomStringConvertible {
    let description: String
}

/// A scratch HOME and XDG_DATA_HOME for one test, removed afterwards.
private struct Scratch {
    let root: URL

    var home: URL { root.appendingPathComponent("home", isDirectory: true) }
    var data: URL { root.appendingPathComponent("data", isDirectory: true) }

    init() throws {
        root = FileManager.default.temporaryDirectory
            .appendingPathComponent("install-no-encrypt-\(UUID().uuidString)", isDirectory: true)
        // remove() is reached only after a successful init, so a failed second
        // creation removes the whole tree here.
        do {
            try FileManager.default.createDirectory(at: home, withIntermediateDirectories: true)
            try FileManager.default.createDirectory(at: data, withIntermediateDirectories: true)
        } catch {
            try? FileManager.default.removeItem(at: root)
            throw error
        }
    }

    /// HOME and XDG_DATA_HOME at the scratch tree. CFFIXED_USER_HOME is set as
    /// the KGFact acceptance harness sets it, so the product's own home lookup
    /// lands in the scratch tree too.
    var environment: [String: String] {
        ["HOME": home.path, "CFFIXED_USER_HOME": home.path, "XDG_DATA_HOME": data.path]
    }

    func remove() {
        try? FileManager.default.removeItem(at: root)
    }
}

/// The environment a product run sees: this process's, minus any `MOOTX01_*`
/// variable a developer exports, plus the scratch overrides.
private func hermeticEnvironment(_ scratch: Scratch) -> [String: String] {
    var environment = ProcessInfo.processInfo.environment.filter { !$0.key.hasPrefix("MOOTX01_") }
    environment.merge(scratch.environment) { _, new in new }
    return environment
}

/// The product binary the test build placed beside this test bundle.
private func productBinary() throws -> URL {
    let binary = Bundle(for: InstallNoEncryptBundleMarker.self).bundleURL
        .deletingLastPathComponent()
        .appendingPathComponent("mootx01")
    guard FileManager.default.isExecutableFile(atPath: binary.path) else {
        throw SetupFailure(description: "the built mootx01 is missing at \(binary.path)")
    }
    return binary
}

/// Collects one install run's stdout line by line, and signals once a line with
/// the wanted prefix has arrived, or the pipe has closed.
private final class InstallOutput: @unchecked Sendable {
    private let lock = NSLock()
    private let wanted: String
    private var pending = Data()
    private var lines: [String] = []

    /// Signalled when a wanted line arrives, or when the output ends.
    let arrived = DispatchSemaphore(value: 0)

    init(wanted: String) {
        self.wanted = wanted
    }

    func receive(_ chunk: Data) {
        lock.lock()
        defer { lock.unlock() }
        guard !chunk.isEmpty else {
            arrived.signal()
            return
        }
        pending.append(chunk)
        while let newline = pending.firstIndex(of: UInt8(ascii: "\n")) {
            let line = String(decoding: pending[pending.startIndex..<newline], as: UTF8.self)
            pending = Data(pending[(newline + 1)...])
            lines.append(line)
            if line.hasPrefix(wanted) {
                arrived.signal()
            }
        }
    }

    var snapshot: [String] {
        lock.lock()
        defer { lock.unlock() }
        return lines
    }
}

/// Runs `install --no-encrypt` in the scratch tree until a line starting with
/// `wanted` is on stdout, or the run ends, or `runDeadline` passes. Then stops
/// it. Returns the lines printed so far.
///
/// S-381 A4: no Keychain write is reachable on this fixture path before SIGKILL.
/// InstallCommand.run's --no-encrypt branch (InstallCommand.swift:96-129) only
/// refreshes the plaintext manifest for .absent/.empty or prints for .ciphertext;
/// its provideKeyWithOrigin call is in the other branch (:147-148).
/// No `--reuse-db`, as in the Rust twin's `run_install`: with stdin not a terminal,
/// handleExistingDatabase leaves the existing estate untouched, so it never opens it.
private func runInstall(_ scratch: Scratch, until wanted: String) throws -> [String] {
    let process = Process()
    process.executableURL = try productBinary()
    process.arguments = ["install", "--no-encrypt", "--target", "claude-code", "--yes"]
    process.environment = hermeticEnvironment(scratch)
    let pipe = Pipe()
    let output = InstallOutput(wanted: wanted)
    pipe.fileHandleForReading.readabilityHandler = { handle in
        output.receive(handle.availableData)
    }
    process.standardOutput = pipe
    process.standardError = FileHandle.nullDevice
    process.standardInput = FileHandle.nullDevice
    try process.run()
    _ = output.arrived.wait(timeout: .now() + runDeadline)
    pipe.fileHandleForReading.readabilityHandler = nil
    if process.isRunning {
        kill(process.processIdentifier, SIGKILL)
    }
    process.waitForExitByPollingIsRunning()
    return output.snapshot
}

/// The posture lines among `lines`.
private func postureLines(_ lines: [String]) -> [String] {
    lines.filter { $0.hasPrefix(posturePrefix) }
}

/// The default estate's directory, which `install` reads as the active estate:
/// `<home>/Library/Application Support/<folder>/databases/default`, as the
/// product places it.
private func defaultEstateDirectory(_ scratch: Scratch) -> URL {
    MootProductIdentity.Storage.applicationSupportDirectory(homeDirectory: scratch.home)
        .appendingPathComponent(EstateCatalogNames.databasesFolder, isDirectory: true)
        .appendingPathComponent(EstateCatalogNames.defaultEstate, isDirectory: true)
}

/// Creates the default estate's manifest the way the product does. `install
/// --no-encrypt` with no database records the plaintext choice in the manifest
/// and prints DISABLED before any wiring, and the run is stopped at that line.
/// No `db create` is involved: the catalog seeds `default`, and `db create`
/// refuses a name that is already registered.
private func plaintextDefaultEstate(_ scratch: Scratch) throws -> URL {
    let directory = defaultEstateDirectory(scratch)
    try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
    let lines = try runInstall(scratch, until: disabledPrefix)
    guard lines.contains(where: { $0.hasPrefix(disabledPrefix) }) else {
        throw SetupFailure(
            description: "the first install did not record the plaintext choice:\n\(lines.joined(separator: "\n"))")
    }
    let manifest = directory.appendingPathComponent(EstateCatalogNames.manifest)
    guard FileManager.default.fileExists(atPath: manifest.path) else {
        throw SetupFailure(description: "the first install wrote no estate manifest at \(manifest.path)")
    }
    return directory
}

@Suite("install --no-encrypt on an existing estate it cannot read", .sharesProcessEnvironment)
struct InstallNoEncryptCiphertextTests {

    @Test("a dangling link at the estate database path cannot be checked, and the manifest is unchanged")
    func danglingLinkCannotBeChecked() throws {
        let scratch = try Scratch()
        defer { scratch.remove() }
        let estate = try plaintextDefaultEstate(scratch)
        let database = estate.appendingPathComponent(EstateCatalogNames.database)
        let manifest = estate.appendingPathComponent(EstateCatalogNames.manifest)
        let missing = scratch.root.appendingPathComponent("no-such-estate.sqlite")
        try FileManager.default.createSymbolicLink(at: database, withDestinationURL: missing)
        let manifestBefore = try Data(contentsOf: manifest)

        let lines = try runInstall(scratch, until: posturePrefix)

        #expect(postureLines(lines) == [unreadableLine], "posture lines printed: \(lines)")
        #expect(try Data(contentsOf: manifest) == manifestBefore,
                "install --no-encrypt changed the estate manifest")
        #expect(try FileManager.default.destinationOfSymbolicLink(atPath: database.path) == missing.path,
                "install --no-encrypt changed the estate path")
    }

    @Test("an estate file that reads as ciphertext still reports ENCRYPTED, and the manifest is unchanged")
    func readableCiphertextStillReportsEncrypted() throws {
        let scratch = try Scratch()
        defer { scratch.remove() }
        let estate = try plaintextDefaultEstate(scratch)
        let database = estate.appendingPathComponent(EstateCatalogNames.database)
        let manifest = estate.appendingPathComponent(EstateCatalogNames.manifest)
        // A stand-in for SQLCipher output: SQLCipher encrypts page 1, header
        // included, so the first 16 bytes never match the plaintext magic. The
        // classifier reads only those bytes, so this exercises the same path.
        try Data(repeating: 0xA5, count: 4096).write(to: database)
        let manifestBefore = try Data(contentsOf: manifest)

        let lines = try runInstall(scratch, until: posturePrefix)

        #expect(postureLines(lines) == [encryptedLine], "posture lines printed: \(lines)")
        #expect(try Data(contentsOf: manifest) == manifestBefore,
                "install --no-encrypt changed the estate manifest")
    }
}
#endif
