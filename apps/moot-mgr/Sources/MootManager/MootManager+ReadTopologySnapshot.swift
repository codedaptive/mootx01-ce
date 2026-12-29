// MootManager+ReadTopologySnapshot.swift
//
// The topology snapshot read of `GET /api/graph`, through the single-slot
// enrichment cache.

import Foundation
import ObserverSink

extension MootManager {
    /// Read the topology snapshot from the shared stats store. The governor
    /// writes one row per estate UUID on its cadence; when no snapshot has been
    /// written yet (fresh start, first duty not complete), or the stored one
    /// cannot be read or decoded or is itself pending, the result is the
    /// `TopologySnapshotRead` defaults (`structurePending` true).
    ///
    /// A decoded snapshot is enriched with FDC labels and written to
    /// `topologyEnrichmentCache`.
    ///
    /// - Parameters:
    ///   - store: The opened stats store.
    ///   - estateKey: The estate whose snapshot to read; nil reads the newest
    ///     snapshot across all estates.
    /// - Returns: The snapshot's structure and enriched descriptors.
    func readTopologySnapshot(store: StatsStore, estateKey: String?) async -> TopologySnapshotRead {
        var read = TopologySnapshotRead()
        guard let snapshotData = try? await store.latestTopologySnapshot(estate: estateKey) else { return read }

        // Enrichment cache: the snapshot only changes when the governor
        // writes (and the dirty check means: only when the estate
        // changed), but the dashboard polls far more often. Decoding the
        // ~1MB payload and running the FDC label enrichment on every
        // poll re-derives identical results — so the decoded+enriched
        // product is cached, keyed by (estateKey, raw bytes). The byte
        // compare is a ~50µs memcmp; a hit skips the JSONDecoder pass
        // and all FDC lookups. Single-slot: the dashboard polls one
        // estate view at a time, and an estate-filter switch just
        // repopulates on the next request.
        if let cached = topologyEnrichmentCache,
           cached.estateKey == estateKey, cached.raw == snapshotData {
            read.nodes = cached.nodes
            read.edges = cached.edges
            read.structurePending = false
            read.generatedTs = cached.generatedTs
            read.folds = cached.folds
            read.bridges = cached.bridges
            read.topologyVersion = cached.topologyVersion
            read.coordinateFrameVersion = cached.coordinateFrameVersion
            read.pendingReasons = []
            read.communities = cached.communities
            return read
        }

        guard let stored = try? JSONDecoder().decode(StoredGraphPayload.self, from: snapshotData),
              !stored.structurePending else { return read }
        read.nodes = stored.nodes
        read.edges = stored.edges
        read.structurePending = false
        read.generatedTs = stored.generatedTs
        read.pendingReasons = []
        // Prefer governor's real community descriptors,
        // enriched with FDC labels (dominantUdcCode passed through as
        // `code` — it drives the digit-derived community color).
        // A nil here keeps the local count-only rollup when the snapshot
        // predates the communities field.
        read.communities = stored.communities.map { Self.enrichCommunities($0, fdc: fdc) }
        read.folds = Self.enrichFolds(stored.folds ?? [], fdc: fdc)
        read.bridges = stored.bridges ?? []
        read.topologyVersion = stored.topologyVersion ?? 2
        read.coordinateFrameVersion = stored.coordinateFrameVersion ?? 0
        topologyEnrichmentCache = (estateKey, snapshotData,
                                   stored.nodes, stored.edges,
                                   read.communities, read.folds, read.bridges,
                                   read.topologyVersion, read.coordinateFrameVersion,
                                   stored.generatedTs)
        return read
    }
}
