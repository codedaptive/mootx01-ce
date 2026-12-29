// MultiEstateMountFailedOpenCleanupTests.swift
//
// Failed-mount cleanup, including its identity guard and removal failures (MOOTX01_CLI_SPEC
// § 5.17). A mount with `estate.json` and no database is a first run: its open creates
// `estate.sqlite` (and SQLite's `-wal`/`-shm` beside it) before `kit.open` runs. When the open
// then fails, `ServeMounts.open` removes the files that open created, after the storage is
// closed. The database counts as created by this open only when it was not there before the
// open and is still the file this open's own `Estate.create` left (the device and inode read
// right after that create returned); a sidecar goes only with such a database, and only when
// it was not there before the open. A file that was there before the open, and a database
// replaced before the final identity check, are not removed; a later replacement can race.
// A removal failure names the mount and the error; the skip and exit status are unchanged.
// Swift port.
//
// The serve cases run a real resident serve through the serve entry, as `MountSkipServe.run`
// does, but bind `ServeMounts.registeredIdentityKeyStoreOverride` to a key store that throws,
// so `kit.open` fails after `LocusKit.Estate.create` has written the mount's database. Nothing
// reaches the login Keychain: the throwing store is the only key store a mount sees. The last
// case calls `ServeMounts.removeFilesCreated` on planted files, for the sidecar rule.

#if os(macOS)
import Foundation
import Testing
@_spi(Testing) import GeniusLocusKit
import LocusKit
@testable import mootx01

/// An identity key store whose every read and write throws, so a registered mount's
/// `kit.open` fails. When `replaceDatabase` is set, it first removes the file there and
/// creates another in its place holding `replacement`, as another process replacing the
/// database would: the open's storage still holds the removed file, so the new one has
/// another inode. When `lockDirectory` is set, it then makes that directory read-only
/// (0o555), so a later removal of a file in it fails; the test restores the mode.
struct ThrowingMountIdentityKeyStore: EstateIdentityKeyStore {
    struct Refused: Error, CustomStringConvertible {
        var description: String { "test identity key store refused" }
    }
    /// What the file `replaceDatabase` creates holds: not a SQLite database.
    static let replacement = Data("a database another process put here\n".utf8)
    let lockDirectory: URL?
    var replaceDatabase: URL? = nil

    private func refuse() -> Refused {
        if let replaceDatabase {
            try? FileManager.default.removeItem(at: replaceDatabase)
            _ = FileManager.default.createFile(atPath: replaceDatabase.path, contents: Self.replacement)
        }
        if let lockDirectory { _ = chmod(lockDirectory.path, 0o555) }
        return Refused()
    }
    func loadPrivateKey(forEstateID estateID: UUID) throws -> Data? { throw refuse() }
    func storePrivateKey(_ keyData: Data, forEstateID estateID: UUID) throws { throw refuse() }
    func deletePrivateKey(forEstateID estateID: UUID) throws {}
}

@Suite("MultiEstateMount: a mount whose open fails leaves no file its open created", .catalogScope, .sharesProcessEnvironment, .quietOutput)
struct MultiEstateMountFailedOpenCleanupTests {

    /// Run `serve --http <port> --db <served> --mount alpha` with the transport seam bound,
    /// the subject rider off, and `keyStore` as every mount's identity key store.
    static func serveMountingAlpha(
        served: EstateRecord, keyStore: ThrowingMountIdentityKeyStore, in scratch: MultiEstateMountScratch
    ) async throws -> (MultiEstateMountRun, [ServedEstate]?) {
        let recorder = ServedRosterRecorder()
        let run = try await FormatStampFixture.withSubjectRiderOff {
            try await ServeMounts.$registeredIdentityKeyStoreOverride.withValue(keyStore) {
                try await ServeCommand.$residentServeOverride.withValue({ roster in
                    recorder.record(roster.map {
                        ServedEstate(name: $0.handle.estateName, uuid: $0.handle.estateUUID)
                    })
                }) {
                    try await MultiEstateMountCLI.run(
                        ["serve", "--http", "\(MountSkipServe.port)", "--db", served.directory.path,
                         "--mount", "alpha"],
                        in: scratch, timeout: MountSkipServe.timeout)
                }
            }
        }
        return (run, recorder.value)
    }

    /// The skip line `alpha` was reported with: one whole stderr line, the `--mount`-only hint,
    /// with the open's error as its reason (`ServeMounts.openFailureReason` prints the error
    /// the kit threw, whose exact wrapping is the kit's).
    static func alphaSkipLine(_ run: MultiEstateMountRun) throws -> String {
        let head = "mootx01 serve: mount 'alpha' skipped: "
        let line = try #require(
            run.stderr.components(separatedBy: "\n").first { $0.hasPrefix(head) },
            "alpha is reported with a skip line; stderr was: \(run.stderr)")
        #expect(line.hasSuffix("; remove `--mount alpha` from the command."),
                "the skip line ends with the --mount hint: \(line)")
        return line
    }

    // slow: one estate is provisioned, then one resident serve starts and creates the mount's
    // database before its open fails.
    @Test("a first-run mount whose open fails after its database was created is skipped, and its directory holds exactly what it held before")
    func firstRunMountLeavesNoFileBehind() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let served = try await FormatStampFixture.provisionCurrent(
            at: scratch.estates.appendingPathComponent("served", isDirectory: true), name: "served")
        let alpha = try #require(try scratch.load().record(named: "alpha"))
        let before = try FormatStampFixture.names(in: alpha.directory)
        #expect(before == ["estate.json"], "alpha starts with its manifest and no database: \(before)")

        let (run, roster) = try await Self.serveMountingAlpha(
            served: served, keyStore: ThrowingMountIdentityKeyStore(lockDirectory: nil), in: scratch)

        let line = try Self.alphaSkipLine(run)
        MountSkipServe.expectCarriedOn(
            run, roster: roster, skip: line, paths: ServeMounts.privatePaths(of: alpha), served: ["served"])
        #expect(try FormatStampFixture.names(in: alpha.directory) == before,
                "nothing is left behind for a mount whose open failed; stderr was: \(run.stderr)")
    }

    // slow: two estates are provisioned, then one resident serve starts.
    @Test("an existing database in a mount whose open fails is left in place")
    func existingDatabaseIsLeftInPlace() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let served = try await FormatStampFixture.provisionCurrent(
            at: scratch.estates.appendingPathComponent("served", isDirectory: true), name: "served")
        let alpha = try #require(try scratch.load().record(named: "alpha"))
        _ = try await FormatStampFixture.provisionCurrent(at: alpha.directory, name: "alpha")
        let uuid = try MountSkipServe.estateUUID(of: alpha)
        let before = try FormatStampFixture.names(in: alpha.directory)

        let (run, roster) = try await Self.serveMountingAlpha(
            served: served, keyStore: ThrowingMountIdentityKeyStore(lockDirectory: nil), in: scratch)

        let line = try Self.alphaSkipLine(run)
        MountSkipServe.expectCarriedOn(
            run, roster: roster, skip: line, paths: ServeMounts.privatePaths(of: alpha), served: ["served"])
        #expect(try FormatStampFixture.names(in: alpha.directory).isSuperset(of: before),
                "no file that was there before the open is removed; stderr was: \(run.stderr)")
        #expect(try MountSkipServe.estateUUID(of: alpha) == uuid, "the existing estate is the one left in place")
    }

    // slow: one estate is provisioned, then one resident serve starts and writes the mount's
    // empty database file before its open fails.
    @Test("an empty database file in a mount whose open fails is a first run, and the file, there before the open, is left in place")
    func emptyDatabaseFileIsLeftInPlace() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let served = try await FormatStampFixture.provisionCurrent(
            at: scratch.estates.appendingPathComponent("served", isDirectory: true), name: "served")
        let alpha = try #require(try scratch.load().record(named: "alpha"))
        #expect(FileManager.default.createFile(atPath: alpha.databaseURL.path, contents: Data()))
        #expect(ServeCommand.isNewEstate(alpha), "a zero-length database file is a first run")

        let (run, roster) = try await Self.serveMountingAlpha(
            served: served, keyStore: ThrowingMountIdentityKeyStore(lockDirectory: nil), in: scratch)

        let line = try Self.alphaSkipLine(run)
        MountSkipServe.expectCarriedOn(
            run, roster: roster, skip: line, paths: ServeMounts.privatePaths(of: alpha), served: ["served"])
        #expect(FileManager.default.fileExists(atPath: alpha.databaseURL.path),
                "the database file was there before the open, so it is not removed; stderr was: \(run.stderr)")
    }

    // slow: one estate is provisioned, then one resident serve starts and creates the mount's
    // database before its open fails.
    @Test("a removal that fails prints one stderr line naming the mount and the error, the mount is still skipped, and the exit status is unchanged")
    func failedRemovalIsReported() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let served = try await FormatStampFixture.provisionCurrent(
            at: scratch.estates.appendingPathComponent("served", isDirectory: true), name: "served")
        let alpha = try #require(try scratch.load().record(named: "alpha"))
        // Declared after the scratch's defer, so it runs first: the tree is writable again
        // before the scratch removes it.
        defer { _ = chmod(alpha.directory.path, 0o755) }

        let (run, roster) = try await Self.serveMountingAlpha(
            served: served, keyStore: ThrowingMountIdentityKeyStore(lockDirectory: alpha.directory), in: scratch)

        let line = try Self.alphaSkipLine(run)
        MountSkipServe.expectCarriedOn(
            run, roster: roster, skip: line, paths: ServeMounts.privatePaths(of: alpha), served: ["served"])
        let head = "mootx01 serve: estate 'alpha': a file its failed open created was not removed: "
        let removalLines = run.stderr.components(separatedBy: "\n").filter { $0.hasPrefix(head) }
        #expect(removalLines.count == 1,
                "one stderr line names the mount and the removal error; stderr was: \(run.stderr)")
        #expect(removalLines.allSatisfy { $0.count > head.count }, "the line carries the error: \(removalLines)")
    }

    // slow: one estate is provisioned, then one resident serve starts and creates the mount's
    // database before its open fails.
    @Test("a database another process put in place of the one a failed open created is left in place")
    func replacedDatabaseIsLeftInPlace() async throws {
        let scratch = try MultiEstateMountScratch()
        defer { scratch.tearDown() }
        let served = try await FormatStampFixture.provisionCurrent(
            at: scratch.estates.appendingPathComponent("served", isDirectory: true), name: "served")
        let alpha = try #require(try scratch.load().record(named: "alpha"))
        #expect(try FormatStampFixture.names(in: alpha.directory) == ["estate.json"],
                "alpha starts with its manifest and no database")

        let (run, roster) = try await Self.serveMountingAlpha(
            served: served,
            keyStore: ThrowingMountIdentityKeyStore(lockDirectory: nil, replaceDatabase: alpha.databaseURL),
            in: scratch)

        let line = try Self.alphaSkipLine(run)
        MountSkipServe.expectCarriedOn(
            run, roster: roster, skip: line, paths: ServeMounts.privatePaths(of: alpha), served: ["served"])
        // The replacement is a plain file with no sidecar of its own; the sidecar rule is the
        // next test's.
        #expect(FileManager.default.contents(atPath: alpha.databaseURL.path) == ThrowingMountIdentityKeyStore.replacement,
                "the file another process put at the database path is left as it is; stderr was: \(run.stderr)")
        #expect(!run.stderr.contains("a file its failed open created was not removed"),
                "nothing was removed, so no removal failed; stderr was: \(run.stderr)")
    }

    @Test("a sidecar goes only with a database that is still the file the open's create left, and only when it was not there before; with no create nothing goes")
    func removalNeedsTheCreatedDatabase() throws {
        let root = FileManager.default.temporaryDirectory
            .appendingPathComponent("a07-identity-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: root) }
        let record = EstateRecord(name: "alpha", directory: root)
        let files = ServeMounts.databaseFiles(of: record)
        let all = Set(files.map(\.lastPathComponent))
        func plant() {
            for url in files where !FileManager.default.fileExists(atPath: url.path) {
                #expect(FileManager.default.createFile(atPath: url.path, contents: Data("x".utf8)))
            }
        }
        func names() throws -> Set<String> { try FormatStampFixture.names(in: root) }

        // The database was replaced after the create: the identity is the removed file's. The
        // removed file is held open while it is replaced, so its inode cannot be reused.
        plant()
        let created = try #require(ServeMounts.FileIdentity.of(record.databaseURL))
        let held = try FileHandle(forReadingFrom: record.databaseURL)
        try FileManager.default.removeItem(at: record.databaseURL)
        #expect(FileManager.default.createFile(atPath: record.databaseURL.path, contents: Data("replacement".utf8)))
        #expect(ServeMounts.FileIdentity.of(record.databaseURL) != created, "the replacement is another file")
        ServeMounts.removeFilesCreated(by: record, existedBefore: [], createdIdentity: created)
        try held.close()
        #expect(try names() == all, "a replaced database and the sidecars beside it are all left")

        // The create never returned, so there is no identity: nothing is removed.
        ServeMounts.removeFilesCreated(by: record, existedBefore: [], createdIdentity: nil)
        #expect(try names() == all, "with no identity from a create nothing is removed")

        // The database is the create's file and the `-wal` was there before the open: the
        // database and the `-shm` go, the `-wal` stays.
        let current = try #require(ServeMounts.FileIdentity.of(record.databaseURL))
        ServeMounts.removeFilesCreated(by: record, existedBefore: [files[1]], createdIdentity: current)
        #expect(try names() == [files[1].lastPathComponent],
                "only the sidecar that was there before the open is left")
    }
}
#endif
