// makeInMemoryStorage.swift
// A fresh InMemory estate storage, for GLK test suites that need an
// unopened in-memory backend.

import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory

/// Create a fresh InMemory storage with a new estate UUID (each call produces a distinct store).
/// The storage is NOT pre-opened with a schema — the GLK lifecycle does that.
public func makeInMemoryStorage() -> InMemoryStorage {
    InMemoryStorage(configuration: EstateConfiguration(
        estateID: UUID(),
        backend: .inMemory
    ))
}
