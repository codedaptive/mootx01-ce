// SnapshotRegistryOps.swift
//
// Snapshot registry and attestation primitives.
//
// A snapshot is a registry row recording WHEN (an HLC), plus
// attestation rows recording WHAT the Merkle roots were at that HLC.
// The registry is a PersistenceKit primitive: it knows nothing about
// wings, drawers, or estates. Upper kits supply the subject_kind
// and subject_id semantics.

import Foundation
import SubstrateTypes

/// Snapshot registry operations on a RowStore.
///
/// These are free functions rather than protocol extensions so they
/// compose with any RowStore-conforming backend without requiring
/// the backend to know about snapshots.
public enum SnapshotRegistryOps {

    /// Create a new snapshot: mint a SnapshotId, record the current HLC,
    /// and write attestation rows for each supplied root.
    ///
    /// - Parameters:
    ///   - rowStore: The backend's row store.
    ///   - hlc: The HLC at which the snapshot is taken.
    ///   - label: Optional human-readable label.
    ///   - createdAt: The wall-clock creation time.
    ///   - attestations: Per-subject Merkle roots to attest.
    /// - Returns: The created `SnapshotRecord`.
    public static func createSnapshot(
        rowStore: any RowStore,
        hlc: HLC,
        label: String?,
        createdAt: Date,
        attestations: [SnapshotAttestation]
    ) async throws -> SnapshotRecord {
        let id = SnapshotId.mint()
        _ = try await rowStore.insert(
            table: SnapshotTables.registry,
            values: [
                "snapshot_id": .text(id.rawValue),
                "hlc": .hlc(hlc),
                "physical_time": .int(hlc.physicalTime),
                "logical_count": .int(Int64(hlc.logicalCount)),
                "node_id": .int(Int64(hlc.nodeID)),
                "label": label.map { .text($0) } ?? .null,
                "created_at": .timestamp(createdAt),
            ]
        )
        for att in attestations {
            let attWithId = SnapshotAttestation(
                snapshotId: id,
                subjectKind: att.subjectKind,
                subjectId: att.subjectId,
                merkleRoot: att.merkleRoot,
                keyVersion: att.keyVersion
            )
            try await insertAttestation(rowStore: rowStore, attestation: attWithId)
        }
        return SnapshotRecord(snapshotId: id, hlc: hlc, label: label, createdAt: createdAt)
    }

    /// List all snapshots, ordered ascending by full HLC (physical,
    /// logical, node), then by snapshot_id.
    ///
    /// Every row is returned; none is dropped.
    ///
    /// - Throws: `StorageError.corruptStoredValue` naming
    ///   `snapshot_registry` and the column, when any row does not decode:
    ///   an HLC column, `snapshot_id` or `created_at`
    ///   (`decodeSnapshotRecord`).
    public static func listSnapshots(rowStore: any RowStore) async throws -> [SnapshotRecord] {
        let rows = try await rowStore.query(
            table: SnapshotTables.registry,
            where: nil,
            orderBy: registryOrder,
            limit: nil,
            offset: nil
        )
        return try rows.map { try decodeSnapshotRecord($0) }
    }

    /// Delete a snapshot and its attestations. Returns true if the
    /// snapshot existed (and was deleted).
    public static func deleteSnapshot(
        rowStore: any RowStore,
        snapshotId: SnapshotId
    ) async throws -> Bool {
        // Delete attestations first (child rows).
        _ = try await rowStore.delete(
            table: SnapshotTables.attestations,
            where: .eq(
                Column(table: SnapshotTables.attestations, name: "snapshot_id"),
                .text(snapshotId.rawValue)
            )
        )
        // Delete registry row.
        let deleted = try await rowStore.delete(
            table: SnapshotTables.registry,
            where: .eq(
                Column(table: SnapshotTables.registry, name: "snapshot_id"),
                .text(snapshotId.rawValue)
            )
        )
        return deleted > 0
    }

    /// Read attestations for a given snapshot.
    public static func attestations(
        rowStore: any RowStore,
        snapshotId: SnapshotId
    ) async throws -> [SnapshotAttestation] {
        let rows = try await rowStore.query(
            table: SnapshotTables.attestations,
            where: .eq(
                Column(table: SnapshotTables.attestations, name: "snapshot_id"),
                .text(snapshotId.rawValue)
            ),
            orderBy: [
                OrderClause(
                    column: Column(table: SnapshotTables.attestations, name: "subject_kind"),
                    direction: .ascending
                ),
                OrderClause(
                    column: Column(table: SnapshotTables.attestations, name: "subject_id"),
                    direction: .ascending
                ),
            ],
            limit: nil,
            offset: nil
        )
        return rows.compactMap { decodeAttestation($0) }
    }
}
