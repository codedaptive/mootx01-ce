// NodeStore.swift
//
// Storage for the estate's containment tree.
//
// NodeStore is an actor wrapping PersistenceKit's Storage, mirroring
// DrawerStore's architecture. It owns:
//   - create-on-demand resolution (§7): derive lookupName from
//     displayName (§8), match active-only by lookupName under parentId,
//     create if absent, return existing if present. Tombstoned nodes
//     are invisible to resolution (§5 no-resurrection guard).
//   - CRUD: getNode, childNodes (active only), tombstoneNode, rootNode.
//   - Invariant enforcement at write time: I-NT-1 single root,
//     I-NT-2 depth consistency (parent.depth + 1, max 3; depth 3 = chest, ADR-026),
//     I-NT-4 name uniqueness within parent (active only),
//     I-NT-5 referential integrity on parent_id.
//
// Create-on-demand is not atomic. `createNode` checks for an active node
// and then inserts, and the actor can run another call while either step
// is suspended, so two concurrent creates of the same name under one parent
// can both insert. The index on (parent_id, lookup_name) is a lookup index,
// not a unique constraint, so the schema does not reject the second row.
//
// Date columns are TEXT ISO8601 (PersistenceKit maps .timestamp to TEXT,
// per fleet rule). The store passes `now` as a Date parameter to every
// mutation method (deterministic-engine rule).
//
// The rest of the actor is in NodeStore+*.swift: +CreateOnDemand, +CreateRoot,
// +Read, +Chests, +StampedChest, +RowDecoding and +ValueExtraction.

import Foundation
import MootProductIdentity
import OSLog
import EngramLib
import PersistenceKit
import SubstrateML
import SubstrateTypes

private let nodeStoreLog = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "LocusKit.NodeStore")

/// Storage for the estate's containment tree.
///
/// Methods are async because every operation touches the actor's
/// isolated Storage. Multi-step paths such as `createNode` and
/// `createRoot` rely on actor serialization rather than
/// `storage.transaction` for their atomicity guarantee.
public actor NodeStore {

    let storage: any Storage

    /// The HLC clock this store stamps node creation with. Same
    /// top/holder split as DrawerStore: nil = top mode (make own node-0
    /// clock, not shared), supplied = holder mode (stamped by GLK's
    /// estate-wide maker).
    var hlc: HLCGenerator

    /// Construct against a Storage. The schema must already be opened
    /// (LocusKitSchema.schema) — NodeStore does not re-open it.
    ///
    /// - Parameter hlc: an injected clock from the top entity (holder
    ///   mode), or `nil` to make this store its own clock (top mode).
    public init(storage: any Storage, hlc: HLCGenerator? = nil) {
        self.storage = storage
        if let injected = hlc {
            self.hlc = injected
        } else {
            self.hlc = HLCGenerator(nodeID: 0)
        }
    }

    // MARK: - Table name

    static let table = "nodes"

    /// Column reference shorthand for the nodes table.
    static func col(_ name: String) -> Column {
        Column(table: table, name: name)
    }

    // MARK: - Tombstone (§5)

    /// Tombstone a node. Sets lifecycle = 1, tombstoned_hlc, tombstoned_at.
    ///
    /// - Parameters:
    ///   - id: the node's UUID.
    ///   - now: deterministic wall-clock for timestamps.
    /// - Returns: the updated node, or nil if not found.
    public func tombstoneNode(id: UUID, now: Date) async throws -> Node? {
        guard let node = try await getNode(id: id) else {
            return nil
        }

        if node.isTombstoned {
            return node
        }

        let nowMs = EpochMillis.from(now)
        let tHlc = try hlc.stamp(now: nowMs)

        _ = try await storage.rowStore.update(
            table: Self.table,
            values: [
                "lifecycle": .int(1),
                "tombstoned_hlc": .hlc(tHlc),
                "tombstoned_at": .timestamp(now),
                "updated_at": .timestamp(now),
            ],
            where: .idEq(Self.col("id"), id)
        )

        return try await getNode(id: id)
    }

    // MARK: - Merkle root update (NT-L3)

    /// Update a node's merkle_root column.
    ///
    /// Called by the Merkle rollup after recomputing a subtree. The
    /// MerkleRoot's 32 raw bytes are stored as a BLOB (NT-Q1).
    ///
    /// - Parameters:
    ///   - nodeId: The node whose merkle_root to update.
    ///   - merkleRoot: The new root hash.
    ///   - now: Deterministic wall-clock for updated_at timestamp.
    public func updateMerkleRoot(
        nodeId: UUID,
        merkleRoot: MerkleRoot,
        now: Date
    ) async throws {
        _ = try await storage.rowStore.update(
            table: Self.table,
            values: [
                "merkle_root": .blob(Data(merkleRoot.bytes)),
                "updated_at": .timestamp(now),
            ],
            where: .idEq(Self.col("id"), nodeId)
        )
    }

    // MARK: - HLC generation

    /// Generate an HLC timestamp. Exposed so callers outside the actor
    /// (e.g. Estate's createSnapshot) can obtain a stamped HLC without
    /// directly accessing the actor-isolated `hlc` property.
    ///
    /// - Throws: `LocusKitError.hlcCounterExhausted` when the generator is
    ///   exhausted; the generator is left unchanged.
    public func generateHLC(nowMs: Int64) throws -> HLC {
        try hlc.stamp(now: nowMs)
    }
}
