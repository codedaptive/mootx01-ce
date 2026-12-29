// DatasetStoreFixtures.swift
//
// The database URL and storages of PostgreSQLDatasetStoreTests (PostgreSQLDatasetStoreTests.swift).

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
// @testable import for pgTypeToColumnType (internal module-level function
// used in the pure-function D8 mapping test).
@testable import PersistenceKitPostgreSQL

// MARK: - Helpers

/// The URL of the test's own database. The trait settles a case with no
/// server before its body runs, so nil means the case lacks the trait.
func pgTestURL() -> String? {
    PostgreSQLTestDatabase.url
}

/// Fresh PostgreSQLStorage on the test's own database. Tests isolate by
/// database, not by estate ID: the PostgreSQL backend does not read the ID.
func datasetStoreMakeStorage(_ cs: String) -> PostgreSQLStorage {
    PostgreSQLStorage(configuration: EstateConfiguration(
        estateID: UUID(),
        backend: .postgresql(connectionString: cs, poolSize: 2)
    ))
}

/// Fresh PostgreSQLStorage for a CALLER-SUPPLIED estate ID.
/// Use this to open a second storage over the same estate (same database,
/// same table names) with a fresh, empty dataset schema cache — simulating
/// what happens after a process restart where `createDataset` was not re-called.
func makeStorageWithID(_ cs: String, estateID: UUID) -> PostgreSQLStorage {
    PostgreSQLStorage(configuration: EstateConfiguration(
        estateID: estateID,
        backend: .postgresql(connectionString: cs, poolSize: 2)
    ))
}
