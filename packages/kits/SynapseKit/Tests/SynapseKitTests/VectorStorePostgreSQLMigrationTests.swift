// VectorStorePostgreSQLMigrationTests.swift
//
// Pins the PostgreSQL statements of the VectorStore v5 → v6 hop.
// The Rust port asserts the same statements.

import Testing
import PersistenceKit
@testable import SynapseKit

@Suite("VectorStore v5 → v6 migration on PostgreSQL", .serialized)
struct VectorStorePostgreSQLMigrationTests {

    /// The hop's PostgreSQL statements, in order. The Rust port pins the same
    /// text.
    static let expectedPostgreSQLStatements = [
        "ALTER TABLE \"vectors\" ADD COLUMN IF NOT EXISTS \"generation\" BIGINT NOT NULL DEFAULT 0",
        "ALTER TABLE \"vectors\" DROP CONSTRAINT IF EXISTS \"vectors_item_id_vector_index_model_id_key\"",
        "ALTER TABLE \"vectors\" DROP CONSTRAINT IF EXISTS \"vectors_item_id_vector_index_model_id_generation_key\"",
        "ALTER TABLE \"vectors\" ADD CONSTRAINT \"vectors_item_id_vector_index_model_id_generation_key\" UNIQUE (\"item_id\", \"vector_index\", \"model_id\", \"generation\")",
    ]

    @Test func v5ToV6HopCarriesThePostgreSQLStatements() throws {
        let hop = try #require(VectorStore.schemaDeclaration.migrations.first {
            $0.fromVersion == 5 && $0.toVersion == 6
        })
        let statements: [String] = hop.operations.compactMap {
            if case .custom(_, let postgresql) = $0 { return postgresql }
            return nil
        }
        #expect(statements == Self.expectedPostgreSQLStatements)
    }

}
