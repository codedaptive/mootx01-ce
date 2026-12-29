// PostgreSQLStorage+EstateOperations.swift
//
// PostgreSQLStorage inventory snapshot and estate-ID schema archive.

import Foundation
import SubstrateTypes
import PersistenceKit
@preconcurrency import PostgresNIO
import Logging

extension PostgreSQLStorage {

    public func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot {
        try await withPostgresRedaction(pool.secretForms) { try await backend.captureInventorySnapshot(limits: limits) }
    }
}
