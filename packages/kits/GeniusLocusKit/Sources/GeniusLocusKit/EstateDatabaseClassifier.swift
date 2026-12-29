import Foundation
import PersistenceKit

public enum EstateDatabaseClassifier {
    private static let formatKitID = "GLKEstateFormat"

    public static func classify(storage: any Storage) async throws -> EstateDatabaseState {
        if case .sqlite = storage.configuration.backend { return try await ledgerState(storage) }
        if try await storageRead({ try await storage.hasNoTables() }) {
            return .new(NewEstateDatabase(identity: try EstateDatabaseIdentity(of: storage)))
        }
        return try await ledgerState(storage)
    }

    public static func sqliteFile(at url: URL) throws -> NewEstateDatabase? {
        guard try sqlitePathIsNew(url) else { return nil }
        return NewEstateDatabase(identity: try .sqlite(at: url))
    }

    private static func sqlitePathIsNew(_ url: URL) throws -> Bool {
        let path = url.path
        var atPath = stat()
        guard lstat(path, &atPath) == 0 else {
            let code = errno
            if code == ENOENT { return true }
            throw EstateFormatError.storage(
                reason: "cannot inspect the database path \(path): \(String(cString: strerror(code)))")
        }
        let kind = atPath.st_mode & S_IFMT
        if kind == S_IFLNK {
            throw EstateFormatError.storage(
                reason: "the database path \(path) is a symbolic link, not a database file")
        }
        if kind == S_IFDIR {
            throw EstateFormatError.storage(
                reason: "the database path \(path) is a directory, not a database file")
        }
        guard kind == S_IFREG else {
            throw EstateFormatError.storage(reason: "the database path \(path) is not a regular file")
        }
        switch EstateOpenPosture.fileState(at: url) {
        case .absent, .empty: return true
        case .plaintext, .ciphertext: return false
        }
    }

    public static func classifyExistingSQLite(storage: any Storage) async throws -> EstateDatabaseState {
        try await ledgerState(storage)
    }

    private static func ledgerState(_ storage: any Storage) async throws -> EstateDatabaseState {
        switch try await storageRead({ try await storage.schemaLedgerVersion(for: formatKitID) }) {
        case .absent: return .notAnEstate
        case .version: return try await stampedState(storage)
        }
    }

    private static func storageRead<T>(_ read: () async throws -> T) async throws -> T {
        do { return try await read() }
        catch { throw EstateFormatError.storage(reason: String(describing: error)) }
    }

    private static func stampedState(_ storage: any Storage) async throws -> EstateDatabaseState {
        guard let found = try await EstateFormatStore(storage: storage).readIfPresent() else {
            return .migrationRequired
        }
        return .stamped(found)
    }
}
