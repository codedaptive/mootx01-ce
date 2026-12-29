// UndeclaredProjectionInMemoryTests+Dataset.swift
//
// UndeclaredProjectionInMemoryTests: the dataset `queryRows`, including a dataset that
// declares no columns. The dataset store is in
// Support/UndeclaredProjectionDatasetFixtures.swift; the suite, its fixtures and
// the dataset fixture rows are in UndeclaredProjectionInMemoryTests.swift.

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing

extension UndeclaredProjectionInMemoryTests {

    @Test func inmemoryDatasetProjectionRefusesAnUndeclaredColumn() async throws {
        let (ds, id) = try await datasetWithRows()
        await #expect(throws: StorageError.undeclaredColumn(table: datasetTableName(id), column: "ghost")) {
            _ = try await ds.queryRows(
                id: id, predicate: nil, orderBy: [], limit: nil, offset: nil,
                columns: ["id", "ghost"])
        }
    }

    @Test func inMemoryDatasetReadsCheckTheProjectionBeforeIsText() async throws {
        let (ds, id) = try await datasetWithRows()
        await #expect(throws: StorageError.undeclaredColumn(table: datasetTableName(id), column: "ghost")) {
            _ = try await ds.queryRows(
                id: id, predicate: .isText(Column(table: "", name: "nope")), orderBy: [], limit: nil, offset: nil,
                columns: ["id", "ghost"])
        }
    }

    @Test func inmemoryDatasetProjectionOfDeclaredColumnsIsUnchanged() async throws {
        let (ds, id) = try await datasetWithRows()
        let rows = try await ds.queryRows(
            id: id, predicate: nil,
            orderBy: [OrderClause(column: Column(table: "", name: "id"))],
            limit: nil, offset: nil,
            columns: ["label"])
        #expect(rows.map(\.values) == [["label": .text("alpha")], ["label": .text("beta")]])
    }

    /// A dataset that declares no columns refuses every well-formed projected name (S-190).
    @Test func inmemoryDatasetWithNoColumnsRefusesEveryProjectedName() async throws {
        let ds = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .inMemory
        )).datasetStore
        let id = UUID()
        try await ds.createDataset(id: id, schema: DatasetSchema(columns: []), indexes: [])
        await #expect(throws: StorageError.undeclaredColumn(table: datasetTableName(id), column: "anything")) {
            _ = try await ds.queryRows(
                id: id, predicate: nil, orderBy: [], limit: nil, offset: nil,
                columns: ["anything"])
        }
    }

    /// A full read (nil or empty column list) of a no-column dataset is not refused and returns no rows.
    @Test func inmemoryDatasetWithNoColumnsFullReadIsNotRefused() async throws {
        let ds = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .inMemory
        )).datasetStore
        let id = UUID()
        try await ds.createDataset(id: id, schema: DatasetSchema(columns: []), indexes: [])
        let unlisted = try await ds.queryRows(
            id: id, predicate: nil, orderBy: [], limit: nil, offset: nil, columns: nil)
        #expect(unlisted.isEmpty)
        let emptyList = try await ds.queryRows(
            id: id, predicate: nil, orderBy: [], limit: nil, offset: nil, columns: [])
        #expect(emptyList.isEmpty)
    }

    /// Identifier syntax is checked before the dataset lookup (S-190, contract C2):
    /// a malformed column name on a dataset that was never created fails as
    /// `invalidIdentifier`, not as a missing-dataset error. Twin of the Rust test
    /// `inmemory_dataset_malformed_column_is_refused_before_the_dataset_lookup`.
    @Test func inmemoryDatasetMalformedColumnIsRefusedBeforeTheDatasetLookup() async throws {
        let ds = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .inMemory
        )).datasetStore
        await #expect(throws: StorageError.invalidIdentifier(name: "bad-name")) {
            _ = try await ds.queryRows(
                id: UUID(), predicate: nil, orderBy: [], limit: nil, offset: nil,
                columns: ["bad-name"])
        }
    }
}
