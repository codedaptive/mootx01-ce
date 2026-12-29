#if GLK_MIGRATION_FLAT_LAYOUT_TO_CATALOG


import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import SubstrateTypes
import Testing
@testable import GeniusLocusKit
@testable import GeniusLocusKitSchemaMigrations
import PersistenceKitSchemaMigrations

@Suite("FlatLayoutMigration", .scratchDirectory)
struct FlatLayoutMigrationTests {
    @Test func runRequiresAdmissionBeforeMovingFiles() throws {
        let directory = try makeConfigurationDirectory()
        let record = defaultRecord(in: directory)
        try write([EstateCatalogNames.database], in: directory)
        #expect(throws: SchemaUpgradeNotAdmitted.self) {
            try FlatLayoutMigration.run(configurationDirectory: directory, into: record, admission: nil)
        }
        #expect(exists(EstateCatalogNames.database, in: directory))
        #expect(!FileManager.default.fileExists(atPath: record.directory.path))
    }

    static let captureNow = Date(timeIntervalSince1970: 1_709_618_828)

    func makeConfigurationDirectory() throws -> URL {
        let url = TestScratch.directory
            .appendingPathComponent("flat-layout-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: url, withIntermediateDirectories: true)
        return url
    }

    func defaultRecord(in configuration: URL) -> EstateRecord {
        EstateRecord(
            name: EstateCatalog.defaultName,
            directory: configuration
                .appendingPathComponent(EstateCatalogNames.databasesFolder, isDirectory: true)
                .appendingPathComponent(EstateCatalog.defaultName, isDirectory: true))
    }

    func write(_ names: [String], in directory: URL) throws {
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        for name in names {
            try Data(name.utf8).write(to: directory.appendingPathComponent(name, isDirectory: false))
        }
    }

    func exists(_ name: String, in directory: URL) -> Bool {
        FileManager.default.fileExists(atPath: directory.appendingPathComponent(name).path)
    }


    func seedCatalogEstate(at record: EstateRecord,
                                   also: ((GeniusLocusKit, EstateHandle) async throws -> Void)? = nil) async throws {
        try FileManager.default.createDirectory(at: record.directory, withIntermediateDirectories: true)
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: record.databaseURL)))
        let owner = OwnerCredentials(ownerIdentifier: "flat-layout-tests")
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: fixedReferenceTime)
        try await kit.seedDefaultWings(for: handle, now: Date(timeIntervalSince1970: 1_700_000_000))
        try await also?(kit, handle)
        try await kit.close(handle)
        await storage.close()
    }

    struct Snapshot {
        let database: Data
        let wal: Data?
        let estateListing: [String]
        let configurationListing: [String]
        let flatFiles: [String: Data]
    }

    func snapshot(configuration: URL, record: EstateRecord) throws -> Snapshot {
        let fm = FileManager.default
        let wal = URL(fileURLWithPath: record.databaseURL.path + "-wal")
        let flatFiles = try Dictionary(uniqueKeysWithValues: FlatLayoutMigration.moveOrder.compactMap { name in
            let url = configuration.appendingPathComponent(name)
            return fm.fileExists(atPath: url.path) ? (name, try Data(contentsOf: url)) : nil
        })
        return try Snapshot(
            database: Data(contentsOf: record.databaseURL),
            wal: fm.fileExists(atPath: wal.path) ? Data(contentsOf: wal) : nil,
            estateListing: fm.contentsOfDirectory(atPath: record.directory.path).sorted(),
            configurationListing: fm.contentsOfDirectory(atPath: configuration.path).sorted(),
            flatFiles: flatFiles)
    }

    func expectUnchanged(_ before: Snapshot, configuration: URL, record: EstateRecord) throws {
        let after = try snapshot(configuration: configuration, record: record)
        #expect(after.database == before.database, "main database bytes remain unchanged")
        if let wal = before.wal {
            #expect(after.wal == wal, "existing WAL bytes remain unchanged")
        } else if let wal = after.wal {
            #expect(wal.isEmpty, "a newly created WAL must be empty")
        }
        let added = Set(after.estateListing).subtracting(before.estateListing)
        let removed = Set(before.estateListing).subtracting(after.estateListing)
        #expect(removed.isEmpty, "existing estate directory entries remain")
        #expect(added.isSubset(of: [record.databaseURL.lastPathComponent + "-wal",
                                    record.databaseURL.lastPathComponent + "-shm"]))
        #expect(after.configurationListing == before.configurationListing)
        #expect(after.flatFiles == before.flatFiles)
    }
}

#if canImport(Security) && canImport(PersistenceKitSQLite)
func makeFlatLayoutKeyCustody() -> any GLKEstateKeyCustody {
    FlatLayoutKeyCustody()
}

private final class FlatLayoutKeyCustody: GLKEstateKeyCustody, @unchecked Sendable {
    private struct Item: Hashable {
        let account: String
        let group: String?
    }

    private let lock = NSLock()
    private var items: [Item: Data] = [:]

    func probeExistingKey(account: String, accessGroup: String?) throws -> Data? {
        lock.withLock {
            if let accessGroup {
                return items[Item(account: account, group: accessGroup)]
            }
            return items.first { $0.key.account == account }?.value
        }
    }

    func keyItemExists(account: String, accessGroup: String?) throws -> Bool {
        try probeExistingKey(account: account, accessGroup: accessGroup) != nil
    }

    func loadExistingKey(account: String, accessGroup: String?) throws -> Data? {
        try probeExistingKey(account: account, accessGroup: accessGroup)
    }

    func loadKey(account: String, accessGroup: String?) throws -> Data {
        guard let key = try probeExistingKey(account: account, accessGroup: accessGroup) else {
            throw StorageError.backendUnavailable(reason: "missing key")
        }
        return key
    }

    func createFirstKey(account: String, accessGroup: String?) throws -> Data {
        throw StorageError.backendUnavailable(reason: "unexpected key creation")
    }

    func storeKey(_ key: Data, account: String, accessGroup: String?) throws {
        try lock.withLock {
            let item = Item(account: account, group: accessGroup)
            guard items[item] == nil else {
                throw StorageError.backendUnavailable(reason: "duplicate key")
            }
            items[item] = key
        }
    }

    func deleteKey(account: String, accessGroup: String?) throws {
        lock.withLock {
            if let accessGroup {
                items.removeValue(forKey: Item(account: account, group: accessGroup))
            } else {
                items = items.filter { $0.key.account != account }
            }
        }
    }
}
#endif

#endif
