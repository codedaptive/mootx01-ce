// Storage+DatasetStore.swift
//
// The protocol default of `Storage.datasetStore`.

import Foundation

public extension Storage {
    /// Default `datasetStore` implementation throws `featureGated("datasetStore")`.
    ///
    /// Backends that implement the DatasetStore surface (SQLiteStorage,
    /// InMemoryStorage, PostgreSQLStorage) override this with a concrete
    /// implementation. Any other conformer, including a third-party one,
    /// inherits this default, which fails loudly at call time instead of
    /// silently at compile time.
    var datasetStore: any DatasetStore {
        get throws {
            throw StorageError.featureGated(feature: "datasetStore")
        }
    }
}
