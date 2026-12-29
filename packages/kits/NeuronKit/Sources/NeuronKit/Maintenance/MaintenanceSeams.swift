// MaintenanceSeams.swift
//
// The maintenance daemon's substrate seams (NEURONKIT_SPEC § 5 B-4a) plus
// the scan-input value types and the cycle report. Mirrors the dreaming
// daemon's reader / sink / report split.
//
// ── Why the daemon talks to seams, not to GLK verbs ──────────────────
// MOOTx01 invariant B-1: NeuronKit never executes SQL and never calls
// LocusKit / SynapseKit / CorpusKit directly; the estate handle is the only
// write surface. The seam protocols decouple the daemon from the GLK surface
// so the daemon can be constructed, tested, and reasoned about without a live
// estate. The production adapters (`EstateMaintenanceSink`,
// `EstateMaintenanceReader`) delegate through GLK's public verb surface (B-1):
// `propose` via `GeniusLocusKit.propose(_:_:now:)` (system-state frames via
// `GeniusLocusKit.proposeSystemState(_:_:now:)`), diary writes via
// `GeniusLocusKit.addDiaryEntry(in:_:now:)`, and drawer reads via
// `GeniusLocusKit.allDrawers(in:limit:)` and `GeniusLocusKit.currentAuditLog(in:)`.
// The daemon references substrate VALUE types (`Drawer`, `UnifiedAuditLog`,
// `DiaryEntry`, `ProposeFrame`, `ProposalKind`) but calls no substrate
// method directly, so B-1 holds.

import Foundation
import GeniusLocusKit

// MARK: - Read seam

/// Read surface the maintenance daemon scans (NEURONKIT_SPEC § 5 B-4a). All
/// six reads are pure inputs — the daemon mutates nothing through this
/// protocol. Dependency seam; the production adapter binds each method to
/// the corresponding estate read.
public protocol MaintenanceSubstrateReader: Sendable {

    /// Active drawers, for the decay scan and the Step 5.9 node-invariant
    /// check. "Active" means not tombstoned and in the currently-believed
    /// state cluster; the adapter applies that filter and may bound the read.
    func activeDrawers() async throws -> [Drawer]

    /// Every active drawer in the estate, unbounded, for the invariant I-3
    /// forbidden-combination scan, which must see every live Cluster-A row.
    func allActiveDrawers() async throws -> [Drawer]

    /// Tombstoned drawers (rows with `tombstonedAt != nil`), for the
    /// tombstone/expunge scan.
    func tombstonedDrawers() async throws -> [Drawer]

    /// Learned-reference observations, for the byReference validity scan.
    func learnedReferences() async throws -> [LearnedReferenceObservation]

    /// The current unified audit log, fed to `AuditChainVerifier.verify`
    /// for the audit-chain integrity monitor (NEURONKIT_SPEC § 9 C-4).
    func currentAuditLog() async throws -> UnifiedAuditLog

    /// Drawers with enrichment status `qid_pending` (provenance bits 36-41 == 1,
    /// cookbook §2.5), at most `limit` rows. `limit` caps the output; the
    /// Swift adapter (`EnrichmentRetryReads`) filters a full-corpus read, so
    /// the scan itself is not O(cap). The maintenance daemon uses these as
    /// input to the QID-pending retry batch.
    /// The adapter returns active (non-tombstoned, Cluster-A) drawers only,
    /// in `(eventTime, content, id)` ascending order. B-10a: internal read,
    /// no trace_limit, no recall-trace rows written.
    func qidPendingDrawers(limit: Int) async throws -> [Drawer]
}
