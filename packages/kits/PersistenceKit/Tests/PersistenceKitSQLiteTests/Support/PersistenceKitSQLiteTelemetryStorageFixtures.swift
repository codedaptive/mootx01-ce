// PersistenceKitSQLiteTelemetryStorageFixtures.swift
// SQLite telemetry tests setup: the schema and a fresh storage per test.

import Foundation
import Testing
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitConformance
import IntellectusLib
import PersistenceKitTestSupport

// MARK: - Schema and storage helpers

let telemetrySchema = SchemaDeclaration(
    kitID: "pk-sqlite-telemetry-test",
    version: 1,
    tables: [
        TableDeclaration(
            name: "items",
            columns: [
                ColumnDeclaration(name: "id", type: .uuid, nullable: false),
                ColumnDeclaration(name: "label", type: .text, nullable: false),
            ],
            primaryKey: ["id"]
        )
    ]
)

/// Open a fresh temp-dir SQLiteStorage for each test.
func telemetryMakeStorage() throws -> SQLiteStorage {
    let url = PersistenceScratchDirectory.url("test.db")
    let cfg = EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url))
    return try SQLiteStorage(configuration: cfg)
}
