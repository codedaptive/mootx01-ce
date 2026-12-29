// IncrementalSchemaFixtures.swift

import Testing
import Foundation
import SQLCipher
import PersistenceKitTestSupport
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
// @testable import for dirtySet (internal) and DirtySet.accumulate/count inspection.
@testable import PersistenceKitReplication

// MARK: - Synthetic schema

enum IncSyntheticSchema {
    static let kitID = "IncrementalReplicationTestKit"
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
                .timestamp("tombstoned_at", nullable: true),
            ],
            primaryKey: ["id"],
            generatedColumns: [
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
            primaryKey: ["topic_id", "seq"],
            appendOnly: true
        )
    }
}

/// A schema carrying one keyed table and one table with NO declared primary
/// key, for the unresolvable-cycle tests (§10.C6, §10.C7).
///
/// An empty `primaryKey` is legal — both DDL emitters guard with
/// `if !primaryKey.isEmpty` and simply omit the PRIMARY KEY clause
/// (`SQLiteSchema.createTable`). Such a table cannot be
/// reconciled: there is no column set on which to compare a source row against
/// a destination row, so a change the session cannot key on it is unresolvable
/// at every granularity.
enum PKLessSyntheticSchema {
    static let kitID = "IncrementalReplicationTestKit"
    static let version = 1

    static var declaration: SchemaDeclaration {
        SchemaDeclaration(
            kitID: kitID,
            version: version,
            tables: [IncSyntheticSchema.itemsTable, keylessTable]
        )
    }

    static var keylessTable: TableDeclaration {
        TableDeclaration(
            name: "keyless",
            columns: [.text("label"), .int("counter")],
            primaryKey: []
        )
    }
}
