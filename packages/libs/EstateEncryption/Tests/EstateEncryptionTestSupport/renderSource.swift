// renderSource.swift
//
// Shared by the encrypted-format fixture generator and gate.

import EstateEncryption
import Foundation
import SQLCipher

private typealias Migrator = EstateEncryptionMigrator

/// Renders the content check for the plaintext estate at `url`, opened with no key.
public func renderSource(_ url: URL, queries: [String]) throws -> String {
    let db = try Migrator.openRaw(path: url.path)
    defer { sqlite3_close_v2(db) }
    return try renderContent(db: db, queries: queries)
}
