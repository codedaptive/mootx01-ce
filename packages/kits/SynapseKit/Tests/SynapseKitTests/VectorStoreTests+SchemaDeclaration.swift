// VectorStoreTests+SchemaDeclaration.swift
//
// VectorStoreTests: the schema version, its span-row, filedAt and v3-to-v4 indexes and migrations. The
// suite: VectorStoreTests.swift; its helpers: VectorStoreTests+Fixtures.swift.

import Testing
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import Foundation
import IntellectusLib
@testable import SynapseKit

extension VectorStoreTests {
    // MARK: - Schema index and projection tests

    /// Guards the current schema version (7): a lower value would skip the
    /// migrations that add the hnsw_graph, generation and span-row indexes.
    @Test func schemaDeclarationIsVersionSeven() {
        #expect(VectorStore.schemaDeclaration.version == 7)
    }

    /// v7: the span write's delete predicate has an index carrying all four
    /// of its terms, declared for fresh estates and migrated onto existing
    /// ones by v6→v7. Without it the planner walks every span row of the
    /// model per drawer.
    @Test func schemaDeclarationContainsSpanRowsIndexAndItsMigration() {
        let idx = VectorStore.schemaDeclaration.indices.first {
            $0.name == "idx_vectors_item_model_kind_generation"
        }
        #expect(idx?.table == "vectors")
        #expect(idx?.columns == ["item_id", "model_id", "kind", "generation"])
        #expect(idx?.unique == false)
        let m = VectorStore.schemaDeclaration.migrations.first { $0.fromVersion == 6 && $0.toVersion == 7 }
        #expect(m?.operations.count == 1)
        if case .addIndex(let decl)? = m?.operations.first {
            #expect(decl.name == "idx_vectors_item_model_kind_generation")
            #expect(decl.columns == ["item_id", "model_id", "kind", "generation"])
        } else {
            Issue.record("v6→v7 migration operation must be .addIndex")
        }
    }

    /// The schema declaration includes idx_vectors_filed_at_item (v4).
    ///
    /// Guards that the index is present in the declared schema so fresh
    /// installs get it immediately (no migration needed) and existing estates
    /// receive it via the v3→v4 migration. The index covers
    /// `recentItemIDs` ORDER BY filed_at DESC, item_id ASC — without it
    /// every call performs a full-table scan + filesort on the vectors table.
    @Test func schemaDeclarationContainsFiledAtItemIndex() {
        let idx = VectorStore.schemaDeclaration.indices.first {
            $0.name == "idx_vectors_filed_at_item"
        }
        #expect(idx != nil, "idx_vectors_filed_at_item must be declared in schema v4")
        #expect(idx?.table == "vectors")
        #expect(idx?.columns == ["filed_at", "item_id"])
        #expect(idx?.unique == false)
    }

    /// v3→v4 migration is declared and well-formed.
    ///
    /// Guards the migration path for existing estates: a v3 estate must
    /// receive exactly one migration that adds idx_vectors_filed_at_item.
    /// If this migration is absent, existing production estates keep their
    /// full-scan behaviour after upgrading.
    @Test func schemaDeclarationHasV3ToV4IndexMigration() {
        let migrations = VectorStore.schemaDeclaration.migrations
        let m = migrations.first { $0.fromVersion == 3 && $0.toVersion == 4 }
        #expect(m != nil, "v3→v4 migration must be present")
        guard let m else { return }
        #expect(m.operations.count == 1,
            "v3→v4 migration must contain exactly one operation (addIndex)")
        if case .addIndex(let decl) = m.operations[0] {
            #expect(decl.name == "idx_vectors_filed_at_item")
            #expect(decl.columns == ["filed_at", "item_id"])
        } else {
            Issue.record("v3→v4 migration operation must be .addIndex")
        }
    }
}
