// SQLiteOpen.swift

import EstateEncryption
import PersistenceKit

/// Opens SQLite databases through EstateEncryption's recorded initialisation check.
public enum SQLiteOpen {
    /// Opens a database and returns SQLite's result code. Throws
    /// `StorageError.sqliteInitializeFailed(rc:)` when the recorded process
    /// initialisation failed; every later routed open is refused until restart
    /// (R-272). Other thrown errors are carried as `StorageError.backendError`.
    public static func sqliteOpenV2(
        _ filename: String,
        _ handle: inout OpaquePointer?,
        _ flags: Int32,
        _ vfs: UnsafePointer<CChar>?
    ) throws -> Int32 {
        do {
            return try EstateEncryptionMigrator.sqliteOpenV2(filename, &handle, flags, vfs)
        } catch EstateEncryptionMigrator.MigrationError.sqliteInitializeFailed(let rc) {
            throw StorageError.sqliteInitializeFailed(rc: rc)
        } catch {
            throw StorageError.backendError(underlying: String(describing: error))
        }
    }
}
