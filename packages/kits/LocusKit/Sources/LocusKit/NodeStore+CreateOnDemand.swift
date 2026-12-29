// NodeStore+CreateOnDemand.swift
//
// Create-on-demand resolution (§7): resolve a node by its normalised
// lookup name under a parent, creating it when no active node matches.

import Foundation
import MootProductIdentity
import OSLog
import EngramLib
import PersistenceKit
import SubstrateML
import SubstrateTypes

extension NodeStore {

    // MARK: - Create-on-demand resolution (§7)

    /// Resolve or create a node under the given parent.
    ///
    /// Derives `lookupName` from `displayName` (§8). Searches for an
    /// active node with that lookupName under `parentId`. If found,
    /// returns the existing node (first-casing wins). If absent, creates
    /// a new node. Tombstoned nodes are invisible to resolution (§5).
    ///
    /// Enforces: I-NT-2 (depth = parent.depth + 1, max 3),
    /// I-NT-4 (no duplicate active lookupName under same parent),
    /// I-NT-5 (parent must exist).
    ///
    /// - Parameters:
    ///   - displayName: the user-visible name (first-writer casing preserved).
    ///   - parentId: the parent node's UUID.
    ///   - now: deterministic wall-clock for timestamps.
    /// - Returns: the resolved or newly created node.
    public func createNode(
        displayName: String,
        parentId: UUID,
        now: Date
    ) async throws -> Node {
        let lookupName = Node.normalizeLookupName(displayName)

        // I-NT-5: parent must exist.
        guard let parent = try await getNode(id: parentId) else {
            throw LocusKitError.invalidContent(
                "NodeStore: parent node \(parentId) does not exist (I-NT-5)")
        }

        // I-NT-2: depth = parent.depth + 1, max 3. Depth 3 is a chest, the
        // internal container below a room (ADR-026, LocusKit spec § 12);
        // chests never nest, so nothing sits below depth 3.
        let childDepth = parent.depth + 1
        if childDepth > 3 {
            throw LocusKitError.invalidContent(
                "NodeStore: depth \(childDepth) exceeds maximum 3 (I-NT-2)")
        }

        // Resolution: find active node by lookupName under this parent.
        // Tombstoned nodes are invisible (§5 no-resurrection guard).
        let existing = try await findActiveNode(
            lookupName: lookupName,
            parentId: parentId
        )
        if let existing {
            return existing
        }

        // No active match — create.
        let id = UUID()
        let nowMs = EpochMillis.from(now)
        let createdHlc = try hlc.stamp(now: nowMs)

        let values: [String: TypedValue] = [
            "id": .idText(id),
            "parent_id": .idText(parentId),
            "display_name": .text(displayName),
            "lookup_name": .text(lookupName),
            "depth": .int(Int64(childDepth)),
            "lifecycle": .int(0),
            "created_hlc": .hlc(createdHlc),
            "created_at": .timestamp(now),
            "updated_at": .timestamp(now),
        ]

        // Not atomic: the check above and this insert are separated by
        // suspension points, so a concurrent create of the same name can
        // insert in between (see the note at the top of NodeStore.swift).
        _ = try await storage.rowStore.insert(
            table: Self.table,
            values: values
        )

        // Re-fetch to return the stored node with all columns populated.
        if let resolved = try await findActiveNode(
            lookupName: lookupName,
            parentId: parentId
        ) {
            return resolved
        }

        throw LocusKitError.databaseUnavailable(
            "NodeStore: create-on-demand resolution failed after insert")
    }

    /// The active node named `displayName` under `parentId`, resolved the
    /// way `createNode` resolves (normalised lookup name), without creating
    /// it. Nil when absent.
    public func findNode(displayName: String, parentId: UUID) async throws -> Node? {
        try await findActiveNode(lookupName: Node.normalizeLookupName(displayName), parentId: parentId)
    }

    // MARK: - Internal helpers

    /// Find an active node by lookupName under a parent.
    private func findActiveNode(
        lookupName: String,
        parentId: UUID
    ) async throws -> Node? {
        let rows = try await storage.rowStore.query(
            table: Self.table,
            where: .and([
                .idEq(Self.col("parent_id"), parentId),
                .eq(Self.col("lookup_name"), .text(lookupName)),
                .eq(Self.col("lifecycle"), .int(0)),
            ]),
            orderBy: [],
            limit: 1,
            offset: nil
        )
        guard let row = rows.first else { return nil }
        return try nodeFromRow(row)
    }
}
