// PostgreSQLStorage+DatasetStore.swift
//
// PostgreSQLStorage DatasetStore surface.

import Foundation
import SubstrateTypes
import PersistenceKit
@preconcurrency import PostgresNIO
import Logging

// MARK: - DatasetStore surface

extension PostgreSQLStorage {
    public var datasetStore: any DatasetStore {
        get throws {
            PostgreSQLRedactingDatasetStore(
                inner: PostgreSQLDatasetStore(backend: backend, cache: rowStore as? CachingRowStore),
                forms: pool.secretForms)
        }
    }
}
