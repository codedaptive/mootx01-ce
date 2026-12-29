// AdmissionOpenSchemaFixtures.swift
// AdmissionOpenTests setup: the rollback-journal ledger fixture and the marker schema.

import CryptoKit
import Foundation
import PersistenceKit
@testable import PersistenceKitSQLite
import PersistenceKitSQLiteConfig
import PersistenceKitTestSupport
import SQLCipher
import SubstrateTypes
import Testing

/// The ledger row and the table a rollback-journal fixture holds: kit `legacy`
/// stamped at version 3 and one `legacy` row. Plain DDL in the default journal
/// mode, so the file stays rollback-journal.
let legacyFixture = [
    "CREATE TABLE _storagekit_migrations (kit_id TEXT PRIMARY KEY, version INTEGER)",
    "INSERT INTO _storagekit_migrations VALUES ('legacy', 3)",
    "CREATE TABLE legacy (id TEXT PRIMARY KEY, body TEXT)",
    "INSERT INTO legacy VALUES ('row-1', 'hello legacy')",
]

/// `markers(id, racer)`: the table `markerSchema` declares.
let markerTable = TableDeclaration(name: "markers", columns: [.text("id"), .text("racer")], primaryKey: ["id"])

/// The kit `first_run` at version 1, migrated by the G8 refusal and replay checks.
let markerSchema = SchemaDeclaration(kitID: "first_run", version: 1, tables: [markerTable])
