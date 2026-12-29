// VectorStore+HNSWCompaction.swift
// HNSW tombstone compaction.

import OSLog

extension VectorStore {

    /// Compact HNSW tombstones for one modelID partition (BETA duty).
    ///
    /// Calls `HNSWIndex.compact()` which rebuilds the live-node graph discarding
    /// tombstoned entries and dead edges. This is a wear-model compaction: HNSW
    /// tombstones accumulate over time as items are updated or deleted; BETA
    /// compaction reclaims their memory and restores graph quality. Safe to call
    /// when no graph exists for `modelID` (no-op).
    public func compactHNSWTombstones(for modelID: String) async throws {
        try shadowAdmission?.enterOrdinary()
        defer { shadowAdmission?.leaveOrdinary() }
        guard let idx = hnswIndices[modelID] else { return }
        await idx.compact()
        // Persist the compacted graph: tombstones have been removed, so the
        // persisted topology must be updated to match the live-node-only graph.
        try await _persistHNSWGraph(for: modelID)
        log.info("VectorStore: HNSW compact completed for modelID=\(modelID, privacy: .public)")
    }

    /// Compact HNSW tombstones for all active modelID partitions (BETA duty).
    ///
    /// Iterates over all active HNSW graphs and calls `compact()` on each.
    /// The product path is NeuronKit's
    /// `HNSWGraphMaintenance.compactFloatIndexTombstones(now:)`, which
    /// DreamingDaemon calls on its BETA cycle; AriaMcpKit's
    /// `EstateHNSWGraphMaintenance` holds the VectorStore behind that seam.
    public func compactAllHNSWTombstones() async throws {
        try shadowAdmission?.enterOrdinary()
        defer { shadowAdmission?.leaveOrdinary() }
        let modelIDs = Array(hnswIndices.keys)
        for modelID in modelIDs {
            try await compactHNSWTombstones(for: modelID)
        }
    }
}
