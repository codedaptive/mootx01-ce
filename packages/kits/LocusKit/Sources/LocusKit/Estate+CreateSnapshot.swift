import Foundation
import MootProductIdentity
import OSLog
import PersistenceKit
import SubstrateLib
import SubstrateTypes
import SubstrateKernel

extension Estate {
    // MARK: - Snapshot attestation

    /// Create a snapshot with Merkle root attestations for every wing
    /// and the estate root, plus any additional attestations from
    /// composition-layer kits (e.g. CorpusKit roots via GeniusLocusKit).
    ///
    /// Reads the current merkle_root from each wing node and the estate
    /// root node, writes them as attestation rows alongside the snapshot
    /// registry entry. The `additionalAttestations` parameter allows the
    /// composition layer to inject attestations from other kits without
    /// LocusKit depending on them directly.
    ///
    /// - Parameters:
    ///   - label: Optional human-readable label for the snapshot.
    ///   - now: Deterministic wall-clock for timestamps.
    ///   - additionalAttestations: Extra attestations from higher kits.
    /// - Returns: The created SnapshotRecord.
    @discardableResult
    public func createSnapshot(
        label: String?,
        now: Date,
        additionalAttestations: [SnapshotAttestation] = []
    ) async throws -> SnapshotRecord {
        // The stamp is drawn before the first write, so an exhausted clock
        // (`LocusKitError.hlcCounterExhausted`) refuses with nothing written.
        let hlc = try await nodeStore.generateHLC(nowMs: EpochMillis.from(now))
        // Barrier: capture defers Merkle rollups off the write path, so node
        // roots may be stale here. Recompute the full tree before attesting so a
        // snapshot always commits the current roots. O(N) but snapshots are rare.
        try await recomputeAllMerkleRoots(now: now)

        var attestations: [SnapshotAttestation] = []
        let dummyId = SnapshotId("")

        // Estate root attestation.
        if let rootNode = try await nodeStore.rootNode() {
            let estateHex = (rootNode.merkleRoot ?? MerkleRoot.empty).hexString
            attestations.append(SnapshotAttestation(
                snapshotId: dummyId,
                subjectKind: "estate",
                subjectId: rootNode.id.uuidString,
                merkleRoot: estateHex
            ))

            // Wing-level attestations.
            let wings = try await nodeStore.childNodes(parentId: rootNode.id)
            for wing in wings {
                let wingHex = (wing.merkleRoot ?? MerkleRoot.empty).hexString
                attestations.append(SnapshotAttestation(
                    snapshotId: dummyId,
                    subjectKind: "wing",
                    subjectId: wing.id.uuidString,
                    merkleRoot: wingHex
                ))
            }
        }

        // Append composition-layer attestations (CorpusKit, etc.).
        attestations.append(contentsOf: additionalAttestations)

        return try await SnapshotRegistryOps.createSnapshot(
            rowStore: store.storage.rowStore,
            hlc: hlc,
            label: label,
            createdAt: now,
            attestations: attestations
        )
    }
}
