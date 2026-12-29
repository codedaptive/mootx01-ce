// MootManager+StoreAccess.swift
//
// Access to the opened stats store.

import Foundation
import MootProductIdentity
import OSLog
import ObserverSink
import PersistenceKit
import AriaLexiconLib
import CognitionKit
import LatticeLib

extension MootManager {
    // MARK: - Store access (for in-process consumers / tests)

    /// The opened stats store, for an in-process consumer that wants to install
    /// a `PersistenceStatsSink` against the manager's store (e.g. the
    /// integration test or a co-resident consumer).
    ///
    /// - Returns: The opened `StatsStore`.
    /// - Throws: `ManagerError.notStarted` if `start()` has not been called.
    public func statsStore() throws -> StatsStore {
        try requireStore()
    }

    // MARK: - Internal helpers

    /// Return the opened store or throw `ManagerError.notStarted`.
    func requireStore() throws -> StatsStore {
        guard let store else { throw ManagerError.notStarted }
        return store
    }
}
