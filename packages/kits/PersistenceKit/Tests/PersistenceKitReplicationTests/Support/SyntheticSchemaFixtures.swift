// SyntheticSchemaFixtures.swift

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import PersistenceKitReplication
import PersistenceKitTestSupport

// MARK: - Synthetic Schema

/// The non-trivial synthetic schema used throughout this test suite.
///
/// `items` table — primary content rows:
///   - `id` UUID (PK)
///   - `adjective_bitmap` Int64 bitmap
///   - `payload` BLOB
///   - `metadata` JSON
///   - `captured_at` ISO-8601 timestamp
///   - `tombstoned_at` nullable ISO-8601 timestamp (soft-delete sentinel)
///   - `state_cluster` GENERATED from (adjective_bitmap & 0xF) — must NOT be
///     written explicitly; the backend computes it.
///
/// `events` table — append-only audit mirror:
///   - `topic_id` UUID (part of composite PK)
///   - `seq` Int64 (part of composite PK)
///   - `hlc_stamp` HLC column
///   - `content` text
///   (appendOnly: true)
enum SyntheticSchema {

    /// KitID used across all tests so schema gates pass.
    static let kitID = "ReplicationTestKit"

    /// Version for all test schemas.
    static let version = 1

    static var declaration: SchemaDeclaration {
        SchemaDeclaration(
            kitID: kitID,
            version: version,
            tables: [itemsTable, eventsTable]
        )
    }

    static var itemsTable: TableDeclaration {
        TableDeclaration(
            name: "items",
            columns: [
                .uuid("id"),
                .bitmap("adjective_bitmap"),
                .blob("payload"),
                .json("metadata"),
                .timestamp("captured_at"),
                .timestamp("tombstoned_at", nullable: true),
            ],
            primaryKey: ["id"],
            generatedColumns: [
                // state_cluster extracts the low 4 bits of the adjective bitmap.
                // This mirrors the GeniusLocus adjective axis layout (state in
                // bits 0–3). The destination backend recomputes this; the replication
                // primitive must filter it from the upsert values dict.
                GeneratedColumn(
                    name: "state_cluster",
                    type: .int,
                    expression: .bitAnd(.column("adjective_bitmap"), .literal(0xF))
                )
            ]
        )
    }

    static var eventsTable: TableDeclaration {
        TableDeclaration(
            name: "events",
            columns: [
                .uuid("topic_id"),
                .int("seq"),
                .hlc("hlc_stamp"),
                .text("content"),
            ],
            primaryKey: ["topic_id", "seq"],  // composite PK
            appendOnly: true
        )
    }
}
