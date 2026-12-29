// MootManager+GraphPayload.swift
//
// The full `GET /api/graph` payload builder.

import Foundation
import MootProductIdentity
import OSLog
import ObserverSink
import PersistenceKit
import AriaLexiconLib
import CognitionKit
import LatticeLib

extension MootManager {
    /// Build the full `GET /api/graph` payload (`level` absent or `full`): the
    /// Topology node-link snapshot. Its `viewLevel` is always "full".
    ///
    /// ## Data sources
    ///
    /// **Structure (nodes/edges):** read from the shared stats store's
    /// `topology_snapshots` table. The autonomic governor writes a snapshot row
    /// per estate on its cadence (default 300s); when no snapshot is available
    /// yet (governor startup pass not complete) `structurePending` is `true`
    /// and `nodes`/`edges` are empty. A faked node graph is worse than an absent
    /// one (MOOT_MGR SPEC §11, GET /api/graph: store-read + community enrichment).
    ///
    /// **Analytic overlay (analytics/communities):** always sourced locally from
    /// the ObserverSink stats store (VizGraph signals emitted by SubstrateML).
    ///
    /// - Parameters:
    ///   - now: Current time, stamped as the snapshot timestamp (caller owns the
    ///     clock — determinism applies to engines, not this projection).
    ///   - estate: Optional estate filter (the `?estate=` query value). Used as
    ///     the estate key for the store lookup; also filters the local analytic
    ///     overlay to the matching estate tag.
    /// - Returns: A `GraphPayload`.
    /// - Throws: `StorageError` / `ManagerError.notStarted`.
    public func graphPayload(now: Date, estate: String? = nil) async throws -> GraphPayload {
        let store = try requireStore()
        let overlay = try await graphAnalytics(store: store, estate: estate)

        // Estate filter "all"/empty/nil — the dashboard's DEFAULT view — reads
        // the newest snapshot across all estates (nil key); an explicit estate
        // filter reads that estate's row.
        let estateKey: String? = (estate?.isEmpty == false && estate != "all") ? estate : nil
        let snapshot = await readTopologySnapshot(store: store, estateKey: estateKey)

        return GraphPayload(
            nodes: snapshot.nodes,
            edges: snapshot.edges,
            // The snapshot's enriched descriptors replace the local count-only fallback.
            communities: snapshot.communities ?? overlay.communities,
            folds: snapshot.folds,
            bridges: snapshot.bridges,
            topologyVersion: snapshot.topologyVersion,
            coordinateFrameVersion: snapshot.coordinateFrameVersion,
            analytics: overlay.analytics,
            structurePending: snapshot.structurePending,
            pending: snapshot.pendingReasons,
            generatedTs: snapshot.generatedTs,
            estate: (estate?.isEmpty == false ? estate! : "all"),
            snapshotTs: Self.iso8601String(from: now)
        )
    }
}
