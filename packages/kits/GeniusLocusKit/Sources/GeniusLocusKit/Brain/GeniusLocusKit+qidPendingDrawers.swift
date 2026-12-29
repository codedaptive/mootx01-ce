// GeniusLocusKit+qidPendingDrawers.swift
//
// GLK brain-layer surface methods for the maintenance daemon's
// QID-pending enrichment retry path (NEURONKIT_SPEC § 5.1).
//
// ── Why this lives in GeniusLocusKit, not NeuronKit ──────────────────
// B-1 invariant: NeuronKit never calls LocusKit directly. The GLK actor
// is the only legal write surface. Two methods (one file each) expose the two
// operations the maintenance daemon's enrichment retry path needs:
//
//   1. `qidPendingDrawers(in:limit:)` — capped list of active drawers
//      whose provenance enrichment-status field (bits 36-41, cookbook
//      §2.5) is set to qid_pending (value 1). B-10a: internal maintenance
//      read, no trace_limit set, no recall-trace rows written.
//
//   2. `updateEnrichmentStatus(in:rowID:newProvenance:changedBy:now:)` —
//      write the new provenance bitmap for a drawer whose Q-ID retry
//      succeeded or whose retry result is recorded. Routes through
//      `Estate.mutateProvenance` (the same path `Estate.mutate(.confirm)`
//      uses for the confirmation field), writing an audit row atomically.
//
// Enrichment-status field layout (cookbook §2.5):
//   provenance bits 36-41, 6-bit field
//   shift = 36, width = 6
//   0 = none (not yet enriched), 1 = qid_pending, 2 = qid_completed,
//   3 = closure_cached, 4-63 reserved.
//
// ── Capped retry batch ────────────────────────────────────────────────
// `qidPendingDrawers` applies a row-limit cap (`QID_RETRY_SCAN_CAP = 64`)
// to its output, so the retry batch is O(cap). The read under it is
// `Estate.allDrawers()`, a full-corpus scan, so the scan itself is
// O(estate); only the batch the daemon works on is capped. The cap is
// intentionally small: Q-ID resolution is expected to be rare and the
// batch should not starve other maintenance scans. Large estates with
// many pending drawers resolve them in successive maintenance cycles.
//
// Drawers are returned in (eventTime, content, id) ascending order (the
// order `Estate.allDrawers()` returns), making the capped batch
// deterministic: same estate + same cap → same rows in the same order.

import Foundation
import LocusKit

public extension GeniusLocusKit {

    /// Active drawers whose enrichment status is `qid_pending`, capped at
    /// `limit`.
    ///
    /// Reads all non-tombstoned, Cluster-A drawers from the estate and filters
    /// to those whose provenance bits 36-41 equal `qid_pending` (value 1 per
    /// cookbook §2.5). Uses `Drawer.enrichmentStatus` (a public computed
    /// property on LocusKit.Drawer that decodes those bits). Limited to `limit`
    /// rows (default `QID_RETRY_SCAN_CAP`) so the maintenance daemon's retry
    /// batch is O(cap); the full-corpus read under it is O(estate).
    ///
    /// B-10a: internal maintenance read — no trace_limit set, no recall-trace
    /// rows written.
    ///
    /// - Parameters:
    ///   - handle: the estate to scan.
    ///   - limit: maximum number of drawers to return.
    /// - Returns: drawers with enrichment status `qid_pending`, in
    ///   (eventTime, content, id) ascending order, capped at `limit`.
    /// - Throws: `GeniusLocusKitError.estateQuiesced` if the estate is quiesced
    ///   or draining (no recall-generation bump);
    ///   `GeniusLocusKitError.estateNotOpen` if the handle is stale.
    func qidPendingDrawers(
        in handle: EstateHandle,
        limit: Int = QID_RETRY_SCAN_CAP
    ) async throws -> [Drawer] {
        try requireMountedForRead(handle)
        let estate = try estate(for: handle)
        let all = try await estate.allDrawers()
        // Filter to active (non-tombstoned, Cluster-A) drawers with
        // enrichment-status qid_pending. `Drawer.enrichmentStatus` decodes
        // provenance bits 36-41. The `isClusterA` check mirrors
        // EstateMaintenanceReader.activeDrawers().
        let pending = all.filter { drawer in
            guard drawer.tombstonedAt == nil && drawer.state.isClusterA else {
                return false
            }
            return drawer.enrichmentStatus == .qidPending
        }
        // Deterministic ordering: (eventTime, content, id) ascending, the
        // order `Estate.allDrawers()` returns.
        // Truncate to cap; successive maintenance cycles handle the remainder.
        return Array(pending.prefix(limit))
    }
}
