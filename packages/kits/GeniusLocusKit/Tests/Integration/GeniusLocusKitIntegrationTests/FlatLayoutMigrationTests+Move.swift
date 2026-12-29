#if GLK_MIGRATION_FLAT_LAYOUT_TO_CATALOG


import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import SubstrateTypes
import Testing
@testable import GeniusLocusKit
@_spi(Testing) import GeniusLocusKit
@testable import GeniusLocusKitSchemaMigrations
import PersistenceKitSchemaMigrations

extension FlatLayoutMigrationTests {
    @Test("A clean configuration directory has nothing to move and is not pending")
    func cleanDirectoryIsNoOp() throws {
        let configuration = try makeConfigurationDirectory()
        let record = defaultRecord(in: configuration)
        #expect(!FlatLayoutMigration.pending(configurationDirectory: configuration, record: record))
        #expect(try FlatLayoutMigration.run(configurationDirectory: configuration, into: record, admission: mintSchemaUpgradeAdmission()) == .nothingToMove)
        #expect(!FileManager.default.fileExists(atPath: record.directory.path))
    }

    @Test("Every flat file the estate owns, and the legacy marker, moves into the record's directory")
    func fullSetMoves() throws {
        let configuration = try makeConfigurationDirectory()
        let record = defaultRecord(in: configuration)
        let names = [
            EstateCatalogNames.database, EstateCatalogNames.databaseWAL, EstateCatalogNames.databaseSHM,
            EstateCatalogNames.queue, EstateCatalogNames.queueWAL, EstateCatalogNames.queueSHM,
            EstateCatalogNames.vectors, EstateCatalogNames.drainLease,
            EstateCatalogNames.manifest, EstateCatalogNames.pid,
            EstateCatalogNames.legacyEncryptionOptOut,
        ]
        #expect(Set(names) == Set(FlatLayoutMigration.moveOrder), "the fixture names every file the capsule moves")
        try write(names + ["daemon.port"], in: configuration)
        #expect(FlatLayoutMigration.pending(configurationDirectory: configuration, record: record))

        let outcome = try FlatLayoutMigration.run(configurationDirectory: configuration, into: record, admission: mintSchemaUpgradeAdmission())
        guard case .moved(let moved) = outcome else {
            Issue.record("expected .moved, got \(outcome)")
            return
        }
        #expect(Set(moved) == Set(names))
        #expect(moved.last == EstateCatalogNames.database, "the main database moves last")
        for name in names {
            #expect(exists(name, in: record.directory), "\(name) at destination")
            #expect(!exists(name, in: configuration), "\(name) gone from source")
        }
        #expect(exists("daemon.port", in: configuration))
        #expect(try Data(contentsOf: record.databaseURL) == Data(EstateCatalogNames.database.utf8))
        #expect(!FlatLayoutMigration.pending(configurationDirectory: configuration, record: record))
        #expect(try FlatLayoutMigration.run(configurationDirectory: configuration, into: record, admission: mintSchemaUpgradeAdmission()) == .nothingToMove)
    }

    @Test("EstateCatalog.open succeeds on the moved estate")
    func catalogOpensMovedEstate() throws {
        let configuration = try makeConfigurationDirectory()
        let record = defaultRecord(in: configuration)
        let flat = configuration.appendingPathComponent("estate.sqlite", isDirectory: false)
        try Data("flat estate bytes".utf8).write(to: flat)

        try EstateCatalog.$scopedConfigurationDirectory.withValue(configuration) {
            #expect(throws: EstateCatalogError.migrationRequired(flat: flat)) {
                try EstateCatalog.open()
            }
            #expect(try FlatLayoutMigration.run(configurationDirectory: configuration, into: record, admission: mintSchemaUpgradeAdmission()) == .moved(files: ["estate.sqlite"]))
            let catalog = try EstateCatalog.open()
            #expect(catalog.active == record)
            #expect(catalog.active.name == "default")
            #expect(try Data(contentsOf: catalog.active.databaseURL) == Data("flat estate bytes".utf8))
        }
    }

    @Test("Only the files present move; a clean-closed estate has no WAL or SHM")
    func partialSetMovesWhatExists() throws {
        let configuration = try makeConfigurationDirectory()
        let record = defaultRecord(in: configuration)
        try write([EstateCatalogNames.database, EstateCatalogNames.vectors], in: configuration)
        let outcome = try FlatLayoutMigration.run(configurationDirectory: configuration, into: record, admission: mintSchemaUpgradeAdmission())
        #expect(outcome == .moved(files: [EstateCatalogNames.vectors, EstateCatalogNames.database]))
        #expect(!exists(EstateCatalogNames.databaseWAL, in: record.directory))
    }

    @Test("Both layouts holding a database is refused and nothing is touched")
    func bothPresentRefuses() throws {
        let configuration = try makeConfigurationDirectory()
        let record = defaultRecord(in: configuration)
        try write([EstateCatalogNames.database, EstateCatalogNames.vectors], in: configuration)
        try write([EstateCatalogNames.database], in: record.directory)
        let outcome = try FlatLayoutMigration.run(configurationDirectory: configuration, into: record, admission: mintSchemaUpgradeAdmission())
        #expect(outcome == .refused(
            flat: configuration.appendingPathComponent(EstateCatalogNames.database, isDirectory: false),
            catalog: record.databaseURL))
        #expect(exists(EstateCatalogNames.database, in: configuration))
        #expect(exists(EstateCatalogNames.vectors, in: configuration))
        #expect(!exists(EstateCatalogNames.vectors, in: record.directory))
        #expect(FlatLayoutMigration.pending(configurationDirectory: configuration, record: record))
    }

    @Test("A non-default or transient record is never the target of the flat estate")
    func otherRecordsAreLeftAlone() throws {
        let configuration = try makeConfigurationDirectory()
        try write([EstateCatalogNames.database], in: configuration)
        let named = EstateRecord(name: "research", directory: configuration.appendingPathComponent("databases/research"))
        let transient = EstateRecord(name: EstateCatalog.defaultName,
                                     directory: configuration.appendingPathComponent("elsewhere/default"),
                                     kind: .transient)
        for record in [named, transient] {
            #expect(!FlatLayoutMigration.pending(configurationDirectory: configuration, record: record))
            #expect(try FlatLayoutMigration.run(configurationDirectory: configuration, into: record, admission: mintSchemaUpgradeAdmission()) == .nothingToMove)
        }
        #expect(exists(EstateCatalogNames.database, in: configuration))
    }

    @Test("The key moves to the new path's account before the database does, and never on a refusal")
    func keyRelocatesBeforeTheDatabaseMoves() throws {
        let configuration = try makeConfigurationDirectory()
        let record = defaultRecord(in: configuration)
        try write([EstateCatalogNames.database, EstateCatalogNames.vectors], in: configuration)
        var calls: [(from: URL, to: URL, databaseStillFlat: Bool)] = []
        let outcome = try FlatLayoutMigration.run(configurationDirectory: configuration, into: record, admission: mintSchemaUpgradeAdmission()) { from, to in
            calls.append((from, to, self.exists(EstateCatalogNames.database, in: configuration)))
            return true
        }
        guard case .moved = outcome else { Issue.record("expected .moved, got \(outcome)"); return }
        #expect(calls.count == 1)
        #expect(calls.first?.from == configuration.appendingPathComponent(EstateCatalogNames.database, isDirectory: false))
        #expect(calls.first?.to == record.databaseURL)
        #expect(calls.first?.databaseStillFlat == true, "the key must be in place before the file leaves")

        let other = try makeConfigurationDirectory()
        let otherRecord = defaultRecord(in: other)
        try write([EstateCatalogNames.database], in: other)
        try write([EstateCatalogNames.database], in: otherRecord.directory)
        var refusedCalls = 0
        _ = try FlatLayoutMigration.run(configurationDirectory: other, into: otherRecord, admission: mintSchemaUpgradeAdmission()) { _, _ in refusedCalls += 1; return true }
        #expect(refusedCalls == 0)

        let third = try makeConfigurationDirectory()
        let thirdRecord = defaultRecord(in: third)
        try write([EstateCatalogNames.database, EstateCatalogNames.vectors], in: third)
        struct KeyFailure: Error {}
        #expect(throws: KeyFailure.self) {
            try FlatLayoutMigration.run(configurationDirectory: third, into: thirdRecord, admission: mintSchemaUpgradeAdmission()) { _, _ in throw KeyFailure() }
        }
        #expect(exists(EstateCatalogNames.database, in: third))
        #expect(exists(EstateCatalogNames.vectors, in: third))
        #expect(!exists(EstateCatalogNames.vectors, in: thirdRecord.directory))
    }

    #if canImport(Security) && canImport(PersistenceKitSQLite)
    @Test("A plaintext flat estate and a keyed destination database refuse before the key step")
    func plaintextFlatEstateWithDestinationDatabaseAndKeyRefuses() throws {
        let configuration = try makeConfigurationDirectory()
        let record = defaultRecord(in: configuration)
        let flat = configuration.appendingPathComponent("estate.sqlite", isDirectory: false)
        try Data("flat estate bytes".utf8).write(to: flat)
        try FileManager.default.createDirectory(at: record.directory, withIntermediateDirectories: true)
        try Data("destination estate bytes".utf8).write(to: record.databaseURL)
        let custody = makeFlatLayoutKeyCustody()
        let flatAccount = KeychainKeyStore.estateAccount(for: flat)
        let destinationAccount = KeychainKeyStore.estateAccount(for: record.databaseURL)
        try custody.storeKey(Data(repeating: 0x42, count: 32), account: destinationAccount, accessGroup: nil)

        let outcome = try FlatLayoutMigration.run(configurationDirectory: configuration, into: record, admission: mintSchemaUpgradeAdmission()) {
            try EstateOpenPosture.relocateKey(from: $0, to: $1, custody: custody)
        }
        #expect(outcome == .refused(flat: flat, catalog: record.databaseURL))
        #expect(try Data(contentsOf: flat) == Data("flat estate bytes".utf8))
        #expect(try Data(contentsOf: record.databaseURL) == Data("destination estate bytes".utf8))
        #expect(try custody.probeExistingKey(account: destinationAccount, accessGroup: nil) == Data(repeating: 0x42, count: 32))
        #expect(try custody.probeExistingKey(account: flatAccount, accessGroup: nil) == nil)
    }

    @Test("Different destination key refuses before any file moves")
    func differentDestinationKeyRefusesBeforeAnyFileMoves() throws {
        let configuration = try makeConfigurationDirectory()
        let record = defaultRecord(in: configuration)
        try write(["estate.sqlite", "estate.vectors.vec"], in: configuration)
        let flat = configuration.appendingPathComponent("estate.sqlite", isDirectory: false)
        let custody = makeFlatLayoutKeyCustody()
        let flatAccount = KeychainKeyStore.estateAccount(for: flat)
        let destinationAccount = KeychainKeyStore.estateAccount(for: record.databaseURL)
        try custody.storeKey(Data(repeating: 0x41, count: 32), account: flatAccount, accessGroup: nil)
        try custody.storeKey(Data(repeating: 0x42, count: 32), account: destinationAccount, accessGroup: nil)

        let outcome = try FlatLayoutMigration.run(configurationDirectory: configuration, into: record, admission: mintSchemaUpgradeAdmission()) {
            try EstateOpenPosture.relocateKey(from: $0, to: $1, custody: custody)
        }
        #expect(outcome == .refusedKeyConflict(destination: record.databaseURL))
        #expect(try Data(contentsOf: flat) == Data("estate.sqlite".utf8))
        #expect(try Data(contentsOf: configuration.appendingPathComponent("estate.vectors.vec")) == Data("estate.vectors.vec".utf8))
        #expect(!FileManager.default.fileExists(atPath: record.directory.path))
        #expect(try custody.probeExistingKey(account: flatAccount, accessGroup: nil) == Data(repeating: 0x41, count: 32))
        #expect(try custody.probeExistingKey(account: destinationAccount, accessGroup: nil) == Data(repeating: 0x42, count: 32))
    }

    @Test("An existing destination key is preserved", arguments: [
        ("equalKey", Optional(Data(repeating: 0x41, count: 32)), Data(repeating: 0x41, count: 32)),
        ("plaintextFlatEstateKeepsLeftoverDestinationKey", Optional<Data>.none, Data(repeating: 0x42, count: 32)),
    ])
    func existingDestinationKeyIsPreserved(_ name: String, flatKey: Data?, destinationKey: Data) throws {
        let configuration = try makeConfigurationDirectory()
        let record = defaultRecord(in: configuration)
        let flat = configuration.appendingPathComponent("estate.sqlite", isDirectory: false)
        try Data("flat estate bytes".utf8).write(to: flat)
        let custody = makeFlatLayoutKeyCustody()
        let flatAccount = KeychainKeyStore.estateAccount(for: flat)
        let destinationAccount = KeychainKeyStore.estateAccount(for: record.databaseURL)
        if let flatKey {
            try custody.storeKey(flatKey, account: flatAccount, accessGroup: nil)
        }
        try custody.storeKey(destinationKey, account: destinationAccount, accessGroup: nil)

        let outcome = try FlatLayoutMigration.run(configurationDirectory: configuration, into: record, admission: mintSchemaUpgradeAdmission()) {
            try EstateOpenPosture.relocateKey(from: $0, to: $1, custody: custody)
        }
        #expect(outcome == .moved(files: ["estate.sqlite"]))
        #expect(try Data(contentsOf: record.databaseURL) == Data("flat estate bytes".utf8))
        #expect(!FileManager.default.fileExists(atPath: flat.path))
        #expect(try custody.probeExistingKey(account: flatAccount, accessGroup: nil) == flatKey)
        #expect(try custody.probeExistingKey(account: destinationAccount, accessGroup: nil) == destinationKey)
    }

    @Test("An encrypted flat estate's key follows it")
    func encryptedFlatEstateKeyFollowsMove() throws {
        let configuration = try makeConfigurationDirectory()
        let record = defaultRecord(in: configuration)
        let flat = configuration.appendingPathComponent("estate.sqlite", isDirectory: false)
        try Data("encrypted estate".utf8).write(to: flat)
        let custody = makeFlatLayoutKeyCustody()
        let oldAccount = KeychainKeyStore.estateAccount(for: flat)
        let newAccount = KeychainKeyStore.estateAccount(for: record.databaseURL)
        let key = Data(repeating: 0x41, count: 32)
        try custody.storeKey(key, account: oldAccount, accessGroup: nil)
        var keyInPlaceBeforeDatabaseMoved = false
        let outcome = try FlatLayoutMigration.run(configurationDirectory: configuration, into: record, admission: mintSchemaUpgradeAdmission()) { from, to in
            let moved = try EstateOpenPosture.relocateKey(from: from, to: to, custody: custody)
            let keyIsInPlace = try custody.probeExistingKey(account: newAccount, accessGroup: nil) == key
            keyInPlaceBeforeDatabaseMoved = FileManager.default.fileExists(atPath: flat.path)
                && !FileManager.default.fileExists(atPath: record.databaseURL.path) && keyIsInPlace
            return moved
        }
        #expect(outcome == .moved(files: ["estate.sqlite"]))
        #expect(keyInPlaceBeforeDatabaseMoved)
        #expect(try custody.probeExistingKey(account: newAccount, accessGroup: nil) == key)
        #expect(try custody.probeExistingKey(account: oldAccount, accessGroup: nil) == nil)
        #expect(!FileManager.default.fileExists(atPath: flat.path))
        #expect(try Data(contentsOf: record.databaseURL) == Data("encrypted estate".utf8))
    }
    #endif

    @Test("An existing destination sidecar refuses the move without overwriting it")
    func destinationSidecarRefusesMove() throws {
        let configuration = try makeConfigurationDirectory()
        let record = defaultRecord(in: configuration)
        try write(["estate.sqlite", "estate.vectors.vec"], in: configuration)
        try FileManager.default.createDirectory(at: record.directory, withIntermediateDirectories: true)
        try Data("destination vectors".utf8).write(to: record.vectorsURL)

        #expect(throws: (any Error).self) {
            try FlatLayoutMigration.run(configurationDirectory: configuration, into: record, admission: mintSchemaUpgradeAdmission()) { _, _ in false }
        }
        #expect(try Data(contentsOf: record.vectorsURL) == Data("destination vectors".utf8))
        #expect(try Data(contentsOf: configuration.appendingPathComponent("estate.vectors.vec")) == Data("estate.vectors.vec".utf8))
        #expect(try Data(contentsOf: configuration.appendingPathComponent("estate.sqlite")) == Data("estate.sqlite".utf8))
        #expect(!FileManager.default.fileExists(atPath: record.databaseURL.path))
    }

    @Test("An interrupted move resumes: siblings already across are skipped, the database completes it")
    func interruptedMoveResumes() throws {
        let configuration = try makeConfigurationDirectory()
        let record = defaultRecord(in: configuration)
        try write([EstateCatalogNames.database, EstateCatalogNames.databaseWAL], in: configuration)
        try write([EstateCatalogNames.vectors, EstateCatalogNames.queue], in: record.directory)
        #expect(FlatLayoutMigration.pending(configurationDirectory: configuration, record: record))
        let outcome = try FlatLayoutMigration.run(configurationDirectory: configuration, into: record, admission: mintSchemaUpgradeAdmission())
        #expect(outcome == .moved(files: [EstateCatalogNames.databaseWAL, EstateCatalogNames.database]))
        for name in [EstateCatalogNames.database, EstateCatalogNames.databaseWAL,
                     EstateCatalogNames.vectors, EstateCatalogNames.queue] {
            #expect(exists(name, in: record.directory), "\(name) at destination")
        }
        #expect(!exists(EstateCatalogNames.database, in: configuration))
    }
}

#endif
