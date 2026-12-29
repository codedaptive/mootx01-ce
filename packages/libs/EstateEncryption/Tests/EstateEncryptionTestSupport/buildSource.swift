// buildSource.swift
//
// Shared by the encrypted-format fixture generator and gate.

import EstateEncryption
import Foundation
import SQLCipher

private typealias Migrator = EstateEncryptionMigrator

/// Builds a plaintext estate at `url` from `sourceSQL`, run as one batch, with no key.
public func buildSource(at url: URL, sourceSQL: String) throws {
    let db = try Migrator.openRaw(path: url.path)
    defer { sqlite3_close_v2(db) }
    try Migrator.exec(db, sql: sourceSQL, step: "build source")
}
