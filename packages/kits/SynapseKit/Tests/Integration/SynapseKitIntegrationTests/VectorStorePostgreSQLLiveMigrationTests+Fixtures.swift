// VectorStorePostgreSQLLiveMigrationTests+Fixtures.swift
//
// Live PostgreSQL migration: the v5 declaration, the expected catalog, and the storage and catalog
// helpers of VectorStorePostgreSQLLiveMigrationTests (VectorStorePostgreSQLLiveMigrationTests.swift).

import Testing
import Foundation
import Synchronization
import EngramLib
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import PersistenceKitTestSupport
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
@testable import SynapseKit

// MARK: - Live PostgreSQL migration

extension VectorStorePostgreSQLLiveMigrationTests {

    /// VectorStore as schema v5 declared it on PostgreSQL: `vectors` without
    /// `generation` and UNIQUE(item_id, vector_index, model_id), `hnsw_graph`
    /// without `generation`, no `vector_generations`, and the v3 → v5 ladder.
    static let v5Declaration: SchemaDeclaration = {
        let v5Indices = [
            IndexDeclaration(name: "idx_vectors_item", table: "vectors", columns: ["item_id"], unique: false),
            IndexDeclaration(name: "idx_vectors_model_item", table: "vectors", columns: ["model_id", "item_id"], unique: false),
            IndexDeclaration(name: "idx_vectors_filed_at_item", table: "vectors", columns: ["filed_at", "item_id"], unique: false),
        ]
        let hnswV5 = TableDeclaration(
            name: "hnsw_graph",
            columns: [
                .text("model_id", nullable: false),
                .int("node_idx", nullable: false),
                .text("node_id", nullable: false),
                .int("layer", nullable: false),
                .blob("neighbours", nullable: false),
            ],
            primaryKey: ["model_id", "node_idx", "layer"]
        )
        let current = VectorStore.schemaDeclaration
        return SchemaDeclaration(
            kitID: current.kitID,
            version: 5,
            tables: [
                TableDeclaration(
                    name: "vectors",
                    columns: [
                        .uuid("id"),
                        .text("item_id", nullable: false),
                        .int("vector_index", nullable: false),
                        .text("model_id", nullable: false),
                        .text("model_version", nullable: false),
                        .int("kind", nullable: false),
                        .int("dim", nullable: false),
                        .blob("payload", nullable: false),
                        .float("scale", nullable: true),
                        .timestamp("filed_at", nullable: false),
                        .json("ext", nullable: true),
                    ],
                    primaryKey: ["id"],
                    uniqueConstraints: [["item_id", "vector_index", "model_id"]]
                ),
                hnswV5,
            ],
            indices: v5Indices,
            migrations: current.migrations.filter { $0.toVersion <= 5 }
        )
    }()

    /// The catalog facts the v6+ schema must show on PostgreSQL, whether the
    /// estate was migrated from v5 or created fresh.
    static let expectedCatalog = [
        "column hnsw_graph.generation bigint NO 0",
        "column vectors.generation bigint NO 0",
        "index idx_vectors_filed_at_item",
        "index idx_vectors_item",
        "index idx_vectors_item_model_kind_generation",
        "index idx_vectors_model_generation",
        "index idx_vectors_model_item",
        "table vector_generations",
        "unique vectors_item_id_vector_index_model_id_generation_key UNIQUE (item_id, vector_index, model_id, generation)",
        "version 7",
    ]

    /// A vectors row in the v5 layout (no `generation`).
    static func v5Row(id: UUID, itemID: String) -> [String: TypedValue] {
        [
            "id": .uuid(id),
            "item_id": .text(itemID),
            "vector_index": .int(0),
            "model_id": .text("pg-migration-model"),
            "model_version": .text("1"),
            "kind": .int(0),
            "dim": .int(256),
            "payload": .blob(Data(repeating: 0xA5, count: 32)),
            "scale": .null,
            "filed_at": .timestamp(Date(timeIntervalSince1970: 1_700_000_000)),
            "ext": .null,
        ]
    }

    /// Open a storage on `url`, run `body`, and close the storage on every
    /// path (a connection dropped unclosed traps in a debug build).
    func withStorage(_ url: String, _ body: (PostgreSQLStorage) async throws -> Void) async throws {
        let storage = PostgreSQLStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .postgresql(connectionString: url, poolSize: 2)))
        do {
            try await body(storage)
        } catch {
            await storage.close()
            throw error
        }
        await storage.close()
    }

    /// The `generation` columns, the vectors indices, the registry table, the
    /// vectors UNIQUE constraint and the stored kit version, read from the
    /// catalog of the estate schema, sorted.
    static func catalog(_ url: String) async throws -> [String] {
        let schema = PostgreSQLStorage.estateSchemaName
        let kitKey = "schema_version:\(VectorStore.schemaDeclaration.kitID)"
        let sql = """
            SELECT 'column ' || table_name || '.' || column_name || ' ' || data_type || ' '
                   || is_nullable || ' ' || coalesce(column_default, '')
              FROM information_schema.columns
             WHERE table_schema = '\(schema)' AND column_name = 'generation'
            UNION ALL
            SELECT 'index ' || indexname FROM pg_indexes
             WHERE schemaname = '\(schema)' AND tablename = 'vectors' AND indexname LIKE 'idx_%'
            UNION ALL
            SELECT 'table ' || table_name FROM information_schema.tables
             WHERE table_schema = '\(schema)' AND table_name = 'vector_generations'
            UNION ALL
            SELECT 'unique ' || conname || ' ' || pg_get_constraintdef(oid) FROM pg_constraint
             WHERE conrelid = '\(schema).vectors'::regclass AND contype = 'u'
            UNION ALL
            SELECT 'version ' || value FROM \(schema)."_storagekit_meta" WHERE key = '\(kitKey)'
            ORDER BY 1
            """
        return try await PostgreSQLTestDatabase.strings(sql, in: url)
    }
}
