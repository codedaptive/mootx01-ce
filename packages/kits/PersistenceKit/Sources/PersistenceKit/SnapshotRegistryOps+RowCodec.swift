// SnapshotRegistryOps+RowCodec.swift
//
// The row encoding and decoding behind `SnapshotRegistryOps`.

import Foundation
import SubstrateTypes

extension SnapshotRegistryOps {

    static func insertAttestation(
        rowStore: any RowStore,
        attestation: SnapshotAttestation
    ) async throws {
        _ = try await rowStore.insert(
            table: SnapshotTables.attestations,
            values: [
                "snapshot_id": .text(attestation.snapshotId.rawValue),
                "subject_kind": .text(attestation.subjectKind),
                "subject_id": .text(attestation.subjectId),
                "merkle_root": .text(attestation.merkleRoot),
                "key_version": attestation.keyVersion.map { .int($0) } ?? .null,
            ]
        )
    }

    /// Decodes one registry row, in the order HLC (`decodeRegistryHlc`),
    /// `snapshot_id` (must be `.text`), `created_at` (must be `.timestamp`).
    /// The first column that does not decode throws
    /// `StorageError.corruptStoredValue` naming it (`corruptRegistryValue`).
    /// `label` is lenient: any value other than `.text` reads nil.
    static func decodeSnapshotRecord(_ row: StorageRow) throws -> SnapshotRecord {
        let hlc = try decodeRegistryHlc(row)
        guard case .text(let id) = row["snapshot_id"] else {
            throw corruptRegistryValue("snapshot_id", row["snapshot_id"])
        }
        guard case .timestamp(let createdAt) = row["created_at"] else {
            throw corruptRegistryValue("created_at", row["created_at"])
        }

        let label: String?
        if case .text(let l) = row["label"] {
            label = l
        } else {
            label = nil
        }

        return SnapshotRecord(
            snapshotId: SnapshotId(id),
            hlc: hlc,
            label: label,
            createdAt: createdAt
        )
    }

    static func decodeAttestation(_ row: StorageRow) -> SnapshotAttestation? {
        guard case .text(let sid) = row["snapshot_id"],
              case .text(let kind) = row["subject_kind"],
              case .text(let subId) = row["subject_id"],
              case .text(let root) = row["merkle_root"]
        else { return nil }

        let keyVersion: Int64?
        if case .int(let kv) = row["key_version"] {
            keyVersion = kv
        } else {
            keyVersion = nil
        }

        return SnapshotAttestation(
            snapshotId: SnapshotId(sid),
            subjectKind: kind,
            subjectId: subId,
            merkleRoot: root,
            keyVersion: keyVersion
        )
    }
}
