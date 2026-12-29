// UndeclaredProjectionDatasetFixtures.swift
//
// The dataset store of UndeclaredProjectionInMemoryTests: the declared dataset
// with its two rows (the columns and rows are in UndeclaredProjectionInMemoryTests.swift).

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing

extension UndeclaredProjectionInMemoryTests {

    /// A dataset with two declared columns and two rows. A dataset store needs no
    /// `open`, as in DatasetStoreTests.
    func datasetWithRows() async throws -> (any DatasetStore, UUID) {
        let ds = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .inMemory
        )).datasetStore
        let id = UUID()
        try await ds.createDataset(id: id, schema: Self.datasetSchema, indexes: [])
        try await ds.appendRows(id: id, rows: Self.datasetRows)
        return (ds, id)
    }
}
