// CorruptReadBackSchemaFixtures.swift
// CorruptReadBackTests setup: each suite's schema.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitSQLite
import SQLCipher
import PersistenceKitTestSupport

extension SQLiteCorruptUUIDReadBackTests {

    /// Schema with a declared .uuid column so readColumn resolves it to .uuid.
    func makeSchema() -> SchemaDeclaration {
        SchemaDeclaration(
            kitID: "CorruptUUIDTest",
            version: 1,
            tables: [
                TableDeclaration(
                    name: "items",
                    columns: [
                        .uuid("row_id"),
                        .uuid("ref_id"),  // second uuid column — this is the one we corrupt
                        .text("label")
                    ],
                    primaryKey: ["row_id"]
                )
            ]
        )
    }
}

extension SQLiteCorruptTimestampReadBackTests {

    func makeSchema() -> SchemaDeclaration {
        SchemaDeclaration(
            kitID: "CorruptTimestampTest",
            version: 1,
            tables: [
                TableDeclaration(
                    name: "events",
                    columns: [
                        .uuid("row_id"),
                        .timestamp("captured_at")
                    ],
                    primaryKey: ["row_id"]
                )
            ]
        )
    }
}
