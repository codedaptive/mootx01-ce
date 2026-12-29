import Foundation
import Testing
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SQLite3
@testable import GeniusLocusKit

@Suite("Estate database classifier (S-195, R-1)", .scratchDirectory)
struct EstateDatabaseClassifierTests {
    private let now = Date(timeIntervalSince1970: 1_790_400_000)
    private let owner = OwnerCredentials(ownerIdentifier: "owner-estate-database-classifier")

    private func scratchURL(_ name: String) -> URL {
        TestScratch.directory.appendingPathComponent("\(name)-\(UUID().uuidString).sqlite3")
    }

    private func sqliteStorage(at url: URL) throws -> SQLiteStorage {
        try SQLiteStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
    }

    private func inMemory() -> InMemoryStorage {
        InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
    }

    /// The refusal is `.storage` and names its cause.
    private func expectStorageRefusal(_ body: () throws -> NewEstateDatabase?, naming needle: String) {
        do {
            let token = try body()
            Issue.record("expected a storage refusal naming \(needle), got \(String(describing: token))")
        } catch let EstateFormatError.storage(reason) {
            #expect(reason.contains(needle), "the refusal names the cause (\(needle)), got \(reason)")
        } catch {
            Issue.record("expected EstateFormatError.storage, got \(error)")
        }
    }

    @Test("a never-opened in-memory storage is new, and the read creates nothing")
    func neverOpenedInMemoryIsNew() async throws {
        let storage = inMemory()
        guard case .new = try await EstateDatabaseClassifier.classify(storage: storage) else {
            Issue.record("a never-opened storage must be new"); return
        }
        #expect(try await storage.schemaLedgerVersion(for: "GLKEstateFormat") == .absent, "no ledger was written")
    }

    @Test("a SQLite storage with no tables is not an estate, never new")
    func aSQLiteStorageWithNoTablesIsNotAnEstateNeverNew() async throws {
        let url = FileManager.default.temporaryDirectory.appendingPathComponent("\(UUID().uuidString).sqlite3")
        let storage = SQLiteConfiguredInMemoryStorage(url: url)
        #expect(try await EstateDatabaseClassifier.classify(storage: storage) == .notAnEstate)
    }

    @Test("an in-memory storage an estate was created on without a stamp is migration required")
    func createdWithoutStampIsMigrationRequired() async throws {
        let storage = inMemory()
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        #expect(try await EstateDatabaseClassifier.classify(storage: storage) == .migrationRequired)
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == nil, "no stamp was written")
    }

    @Test(arguments: [
        (EstateFormatVersion.v1_17, EstateDatabaseState.stamped(.v1_17)),
        (EstateFormatVersion.current, EstateDatabaseState.stamped(.current)),
    ])
    func stampedReadsBack(version: EstateFormatVersion, expected: EstateDatabaseState) async throws {
        let storage = inMemory()
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        try await EstateFormatStore(storage: storage).stamp(version, now: now)
        #expect(try await EstateDatabaseClassifier.classify(storage: storage) == expected)
    }

    @Test("a failed catalog read is a storage failure, never new")
    func failedCatalogReadIsStorage() async throws {
        let storage = try sqliteStorage(at: scratchURL("classify-closed"))
        await storage.close()
        await #expect(throws: EstateFormatError.self) { _ = try await EstateDatabaseClassifier.classify(storage: storage) }
        await #expect(throws: EstateFormatError.self) {
            _ = try await EstateDatabaseClassifier.classifyExistingSQLite(storage: storage)
        }
    }

    @Test("an absent SQLite path and a zero-length file are new")
    func absentAndEmptyAreNew() throws {
        let url = scratchURL("classify-new")
        #expect(try EstateDatabaseClassifier.sqliteFile(at: url) != nil, "an absent path is new")
        #expect(!FileManager.default.fileExists(atPath: url.path), "the classification created nothing")
        #expect(FileManager.default.createFile(atPath: url.path, contents: Data()))
        #expect(try EstateDatabaseClassifier.sqliteFile(at: url) != nil, "a zero-length file is new (R-38)")
        let size = try FileManager.default.attributesOfItem(atPath: url.path)[.size] as? Int
        #expect(size == 0, "and is still empty")
    }

    @Test("a non-empty SQLite file with no ledger is not an estate")
    func foreignFileIsNotAnEstate() async throws {
        let url = scratchURL("classify-foreign")
        var db: OpaquePointer?
        let opened = try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil)
        #expect(opened == SQLITE_OK)
        #expect(sqlite3_exec(db, "CREATE TABLE notes (body TEXT); INSERT INTO notes VALUES ('x');", nil, nil, nil) == SQLITE_OK)
        sqlite3_close(db)

        #expect(try EstateDatabaseClassifier.sqliteFile(at: url) == nil, "a non-empty file is opened, not created over")
        let storage = try sqliteStorage(at: url)
        #expect(try await EstateDatabaseClassifier.classifyExistingSQLite(storage: storage) == .notAnEstate)
        #expect(try await storage.schemaLedgerVersion(for: "GLKEstateFormat") == .absent, "no ledger was written")
        await storage.close()
    }

    @Test("an initialized SQLite estate without a stamp is migration required, and a stamp reads back")
    func initializedSQLiteWithoutStamp() async throws {
        let url = scratchURL("classify-initialized")
        let first = try sqliteStorage(at: url)
        _ = try await LocusKit.Estate.create(storage: first, owner: owner, now: now)
        await first.close()

        #expect(try EstateDatabaseClassifier.sqliteFile(at: url) == nil)
        let storage = try sqliteStorage(at: url)
        #expect(try await EstateDatabaseClassifier.classifyExistingSQLite(storage: storage) == .migrationRequired)
        try await EstateFormatStore(storage: storage).stamp(.v1_17, now: now)
        #expect(try await EstateDatabaseClassifier.classifyExistingSQLite(storage: storage) == .stamped(.v1_17))
        await storage.close()
    }

    @Test("a directory at the database path is refused with no token")
    func directoryIsRefused() throws {
        let url = scratchURL("classify-dir")
        try FileManager.default.createDirectory(at: url, withIntermediateDirectories: false)
        expectStorageRefusal({ try EstateDatabaseClassifier.sqliteFile(at: url) }, naming: "is a directory")
        #expect(try FileManager.default.contentsOfDirectory(atPath: url.path).isEmpty, "nothing was written into it")
    }

    @Test("a link to a directory is refused with no token")
    func linkToDirectoryIsRefused() throws {
        let target = TestScratch.directory.appendingPathComponent("elsewhere-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: target, withIntermediateDirectories: false)
        let url = scratchURL("classify-link-dir")
        try FileManager.default.createSymbolicLink(at: url, withDestinationURL: target)
        expectStorageRefusal({ try EstateDatabaseClassifier.sqliteFile(at: url) }, naming: "is a symbolic link")
        #expect(try FileManager.default.contentsOfDirectory(atPath: target.path).isEmpty, "nothing was written")
    }

    @Test("a dangling link is refused and its target is not created")
    func danglingLinkIsRefused() throws {
        let target = scratchURL("missing")
        let url = scratchURL("classify-link-dangling")
        try FileManager.default.createSymbolicLink(at: url, withDestinationURL: target)
        expectStorageRefusal({ try EstateDatabaseClassifier.sqliteFile(at: url) }, naming: "is a symbolic link")
        #expect(!FileManager.default.fileExists(atPath: target.path), "the link's target was not created")
    }

    /// A link to a regular file, an estate or a zero-length one, is refused
    /// too: PersistenceKit opens no database through a link, so it is neither
    /// new nor opened, and no estate is created through a link (R-46).
    @Test("a link to a regular file is refused, never new")
    func linkToRegularFileIsRefused() async throws {
        let estate = scratchURL("estate-target")
        let first = try sqliteStorage(at: estate)
        _ = try await LocusKit.Estate.create(storage: first, owner: owner, now: now)
        await first.close()
        let toEstate = scratchURL("to-estate")
        try FileManager.default.createSymbolicLink(at: toEstate, withDestinationURL: estate)
        expectStorageRefusal({ try EstateDatabaseClassifier.sqliteFile(at: toEstate) }, naming: "is a symbolic link")
        let empty = scratchURL("empty-target")
        #expect(FileManager.default.createFile(atPath: empty.path, contents: Data()))
        let toEmpty = scratchURL("to-empty")
        try FileManager.default.createSymbolicLink(at: toEmpty, withDestinationURL: empty)
        expectStorageRefusal({ try EstateDatabaseClassifier.sqliteFile(at: toEmpty) }, naming: "is a symbolic link")
        let size = try FileManager.default.attributesOfItem(atPath: empty.path)[.size] as? Int
        #expect(size == 0, "the target is still empty")
    }

    @Test("an unsearchable parent is refused, never new")
    func unsearchableParentIsRefused() throws {
        let parent = TestScratch.directory.appendingPathComponent("locked-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: parent, withIntermediateDirectories: false)
        try FileManager.default.setAttributes([.posixPermissions: 0o000], ofItemAtPath: parent.path)
        defer { try? FileManager.default.setAttributes([.posixPermissions: 0o700], ofItemAtPath: parent.path) }
        expectStorageRefusal({ try EstateDatabaseClassifier.sqliteFile(at: parent.appendingPathComponent("estate.sqlite3")) },
                             naming: "cannot inspect")
    }
}
