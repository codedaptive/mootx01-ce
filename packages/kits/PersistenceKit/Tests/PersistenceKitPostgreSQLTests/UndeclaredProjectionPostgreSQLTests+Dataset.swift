// UndeclaredProjectionPostgreSQLTests+Dataset.swift
//
// UndeclaredProjectionPostgreSQLTests: dataset queryRows projections
// (UndeclaredProjectionPostgreSQLTests.swift holds the suite and its traits).

import Testing
import Foundation
import PersistenceKit
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import SubstrateTypes

extension UndeclaredProjectionPostgreSQLTests {
    // MARK: - Dataset queryRows

    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage),
          .freshPostgreSQLDatabase)
    func postgresDatasetProjectionRefusesAnUndeclaredColumn() async throws {
        try await withItemsStorage { storage in
            let ds = try storage.datasetStore
            let id = UUID()
            try await ds.createDataset(id: id, schema: Self.datasetSchema, indexes: [])
            try await ds.appendRows(id: id, rows: Self.datasetRows)
            await #expect(throws: StorageError.undeclaredColumn(table: datasetTableName(id), column: "ghost")) {
                _ = try await ds.queryRows(
                    id: id, predicate: nil, orderBy: [], limit: nil, offset: nil,
                    columns: ["id", "ghost"])
            }
        }
    }

    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage),
          .freshPostgreSQLDatabase)
    func postgresDatasetProjectionOfDeclaredColumnsIsUnchanged() async throws {
        try await withItemsStorage { storage in
            let ds = try storage.datasetStore
            let id = UUID()
            try await ds.createDataset(id: id, schema: Self.datasetSchema, indexes: [])
            try await ds.appendRows(id: id, rows: Self.datasetRows)
            let rows = try await ds.queryRows(
                id: id, predicate: nil,
                orderBy: [OrderClause(column: Column(table: "", name: "id"))],
                limit: nil, offset: nil,
                columns: ["label"])
            #expect(rows.map(\.values) == [["label": .text("alpha")], ["label": .text("beta")]])
        }
    }

    /// A dataset that declares no columns has an empty declared set, so a
    /// projected read refuses every well-formed name (S-190): the declared set is
    /// always built from the schema, never skipped for an empty one. Twin of the
    /// Rust test `postgres_dataset_with_no_columns_refuses_every_projected_name`.
    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage),
          .freshPostgreSQLDatabase)
    func postgresDatasetWithNoColumnsRefusesEveryProjectedName() async throws {
        try await withItemsStorage { storage in
            let ds = try storage.datasetStore
            let id = UUID()
            try await ds.createDataset(id: id, schema: DatasetSchema(columns: []), indexes: [])
            await #expect(throws: StorageError.undeclaredColumn(table: datasetTableName(id), column: "anything")) {
                _ = try await ds.queryRows(
                    id: id, predicate: nil, orderBy: [], limit: nil, offset: nil,
                    columns: ["anything"])
            }
        }
    }

    /// Positive twin: a full read of the no-column dataset, with no column list or
    /// an empty one, is not refused. The dataset holds no rows, so each read returns
    /// none.
    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage),
          .freshPostgreSQLDatabase)
    func postgresDatasetWithNoColumnsFullReadIsNotRefused() async throws {
        try await withItemsStorage { storage in
            let ds = try storage.datasetStore
            let id = UUID()
            try await ds.createDataset(id: id, schema: DatasetSchema(columns: []), indexes: [])
            let rows = try await ds.queryRows(
                id: id, predicate: nil, orderBy: [], limit: nil, offset: nil, columns: nil)
            #expect(rows.isEmpty)
            let emptyListRows = try await ds.queryRows(
                id: id, predicate: nil, orderBy: [], limit: nil, offset: nil, columns: [])
            #expect(emptyListRows.isEmpty)
        }
    }

    /// Identifier syntax is checked before the dataset lookup (S-190, contract C2):
    /// a malformed column name on a dataset that was never created fails as
    /// `invalidIdentifier`, not as a backend error from the schema derivation.
    /// Twin of the Rust test
    /// `postgres_dataset_malformed_column_is_refused_before_the_dataset_lookup`.
    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage),
          .freshPostgreSQLDatabase)
    func postgresDatasetMalformedColumnIsRefusedBeforeTheDatasetLookup() async throws {
        try await withItemsStorage { storage in
            let ds = try storage.datasetStore
            await #expect(throws: StorageError.invalidIdentifier(name: "bad-name")) {
                _ = try await ds.queryRows(
                    id: UUID(), predicate: nil, orderBy: [], limit: nil, offset: nil,
                    columns: ["bad-name"])
            }
        }
    }
}
