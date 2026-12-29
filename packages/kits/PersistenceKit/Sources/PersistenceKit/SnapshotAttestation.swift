// SnapshotAttestation.swift
//
// A snapshot attestation row: WHAT a subject's Merkle root was at the
// snapshot's HLC (`SnapshotRegistryOps`).

import Foundation

/// A row in the `snapshot_attestations` table.
public struct SnapshotAttestation: Sendable, Equatable {
    public let snapshotId: SnapshotId
    public let subjectKind: String
    public let subjectId: String
    public let merkleRoot: String
    /// HMAC key version if this attestation is commitment-bearing (§17).
    public let keyVersion: Int64?

    public init(
        snapshotId: SnapshotId,
        subjectKind: String,
        subjectId: String,
        merkleRoot: String,
        keyVersion: Int64? = nil
    ) {
        self.snapshotId = snapshotId
        self.subjectKind = subjectKind
        self.subjectId = subjectId
        self.merkleRoot = merkleRoot
        self.keyVersion = keyVersion
    }
}
