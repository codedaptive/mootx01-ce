import Foundation
import GeniusLocusKit
import PersistenceKit
import PersistenceKitSQLite

extension AriaMCPMain {
    static func checkedSQLiteStorage(
        databaseURL: URL, encryption: EstateEncryptionConfig, frozen: Bool
    ) async throws -> (storage: SQLiteStorage, newDatabase: NewEstateDatabase?) {
        try FileManager.default.createDirectory(
            at: databaseURL.deletingLastPathComponent(), withIntermediateDirectories: true)
        let newDatabase: NewEstateDatabase?
        do {
            newDatabase = try EstateDatabaseClassifier.sqliteFile(at: databaseURL)
        } catch let error as EstateFormatError {
            throw SQLitePathError(underlying: error)
        } catch {
            throw SQLitePathError(underlying: .storage(reason: String(describing: error)))
        }
        let configuration = EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: databaseURL, busyTimeout: 5.0),
            encryptionConfig: encryption)
        if let newDatabase {
            return (try SQLiteStorage(configuration: configuration), newDatabase)
        }
        return (try await admittedCurrentEstate(
            configuration: configuration, databaseURL: databaseURL, frozen: frozen), nil)
    }

    private static func admittedCurrentEstate(
        configuration: EstateConfiguration, databaseURL: URL, frozen: Bool
    ) async throws -> SQLiteStorage {
        guard let storage = try SQLiteStorage.admit(configuration: configuration) else {
            throw SQLitePathError(underlying: .storage(
                reason: "the database at \(databaseURL.path) disappeared before it could be opened"))
        }
        do {
            switch try await EstateDatabaseClassifier.classifyExistingSQLite(storage: storage) {
            case .stamped(let found):
                try admitEstateStamp(found)
                if frozen {
                    try await storage.activateFrozen()
                } else {
                    try await storage.activate()
                }
                return storage
            case .migrationRequired:
                throw EstateFormatError.migrationRequired(current: .current, cause: .unstamped)
            case .notAnEstate:
                throw try await notAnEstateRefusal(storage: storage, databaseURL: databaseURL)
            case .new:
                throw EstateFormatError.storage(
                    reason: "the classifier returned a new-database token for the existing file at \(databaseURL.path)")
            }
        } catch {
            await storage.close()
            throw error
        }
    }

    /// The refusal for a file with no ledger, keyed on the catalog alone: the
    /// `_storagekit_audit` base table marks a pre-ledger estate. The read goes
    /// through the admitted connection and writes nothing.
    private static func notAnEstateRefusal(storage: SQLiteStorage, databaseURL: URL) async throws -> any Error {
        let holdsAuditTable: Bool
        do {
            holdsAuditTable = try await storage.auditTableExists()
        } catch {
            throw EstateFormatError.storage(reason: String(describing: error))
        }
        return holdsAuditTable ? PreLedgerRefusal(path: databaseURL.path) : CreationRefusal.notAnEstate
    }
}
