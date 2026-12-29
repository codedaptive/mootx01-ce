// NodeStore+CreateRoot.swift
//
// Creation of the estate root node (I-NT-1: exactly one root).

import Foundation
import MootProductIdentity
import OSLog
import EngramLib
import PersistenceKit
import SubstrateML
import SubstrateTypes

extension NodeStore {

    /// Create the estate root node (depth 0, no parent).
    ///
    /// Enforces I-NT-1: exactly one root. If a root already exists,
    /// returns the existing root.
    ///
    /// - Parameters:
    ///   - displayName: display name for the root (typically "Estate").
    ///   - now: deterministic wall-clock for timestamps.
    /// - Returns: the root node.
    public func createRoot(
        displayName: String,
        now: Date
    ) async throws -> Node {
        // Check if root already exists (I-NT-1).
        if let existing = try await rootNode() {
            return existing
        }

        let lookupName = Node.normalizeLookupName(displayName)
        let id = UUID()
        let nowMs = EpochMillis.from(now)
        let createdHlc = try hlc.stamp(now: nowMs)

        let values: [String: TypedValue] = [
            "id": .idText(id),
            "display_name": .text(displayName),
            "lookup_name": .text(lookupName),
            "depth": .int(0),
            "lifecycle": .int(0),
            "created_hlc": .hlc(createdHlc),
            "created_at": .timestamp(now),
            "updated_at": .timestamp(now),
        ]

        _ = try await storage.rowStore.insert(
            table: Self.table,
            values: values
        )

        // Re-fetch to return the stored node.
        if let root = try await rootNode() {
            return root
        }

        throw LocusKitError.databaseUnavailable(
            "NodeStore: root creation failed")
    }
}
