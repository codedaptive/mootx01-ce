import EstateEncryption
import Foundation
import SQLCipher

private typealias Migrator = EstateEncryptionMigrator

/// Create a plaintext database at `url` and run `sql` in it, through a raw open
/// with no key. The connection is closed before this returns, so the file holds
/// the statements' effects and nothing is left open.
public func seedPlaintext(at url: URL, sql: String) throws {
    let db = try Migrator.openRaw(path: url.path)
    defer { sqlite3_close_v2(db) }
    try Migrator.exec(db, sql: sql, step: "seed")
}
