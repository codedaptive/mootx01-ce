// Over 150 lines: every method calls the reader's private stored closures, so they stay in its file (S-551 item 4).

import Foundation
import GeniusLocusKit
import LocusKit

/// Production adapter that binds `MaintenanceSubstrateReader` to a live
/// GeniusLocusKit estate (NEURONKIT_SPEC § 5 B-4a).
///
/// `MaintenanceSubstrateReader` is the read seam the daemon uses during a
/// cycle. This adapter satisfies it by delegating to GLK estate reads that
/// are B-1-compliant calls through the public GeniusLocusKit verb surface.
///
/// ── Why this lives in NeuronKit, not GeniusLocusKit ──────────────────
/// `MaintenanceSubstrateReader` is declared here in NeuronKit. A conforming
/// type must import NeuronKit. GeniusLocusKit is a dependency of NeuronKit
/// (GLK sits below NK in the stack), so GLK cannot import NK without creating
/// a circular package dependency. NeuronKit is the only package that can see
/// both the protocol and the GLK estate surface, making it the natural home
/// for this adapter — the same constraint that placed `EstateDreamingReader`
/// here.
///
/// ── Scan strategy ────────────────────────────────────────────────────
/// Every drawer read delegates to `GeniusLocusKit.allDrawers(in:limit:)`.
/// `activeDrawers()` and `tombstonedDrawers()` pass `maintenanceScanCap`
/// (512), applied at the storage tier, so their I/O is O(cap).
/// `allActiveDrawers()` passes `nil` (the full corpus) because the I-3 scan
/// must see every live Cluster-A drawer (NEURONKIT_SPEC § 5 B-4a). B-10a: all
/// reads are internal (no trace_limit set, no recall-trace rows written).
///
/// ── Reference drift (real reads) ─────────────────────────────────────
/// `learnedReferences()` reads all non-tombstoned `LearnedReference`
/// rows from the estate via `GeniusLocusKit.recallLearnedReferences(_:)`.
/// Each reference's `driftSeverity` operational-bitmap axis (bits 6–11,
/// cookbook § 2.4) is mapped to a drift fraction:
///
///   DriftSeverity.none     → 0.0
///   DriftSeverity.minor    → 0.25
///   DriftSeverity.major    → 0.50
///   DriftSeverity.critical → 1.0
///
/// The fraction is compared against `MaintenancePolicy.byReferenceDriftThreshold`
/// (default 0.25) by the daemon's pure decision core. A `.none`-severity
/// reference produces drift 0.0, which is below the default threshold — correctly
/// silent for freshly-learned references that have not yet drifted.
public struct EstateMaintenanceReader: MaintenanceSubstrateReader {

    /// Maximum number of drawers the bounded reads (`activeDrawers()`,
    /// `tombstonedDrawers()`) fetch per scan, keeping those scans O(cap)
    /// rather than O(estate). 512 covers typical small-to-medium estates
    /// fully; large estates get a representative sample. The storage layer
    /// applies the LIMIT before any in-process filtering.
    private static let maintenanceScanCap = 512

    /// Every drawer in the estate, tombstoned included, up to the given row
    /// count; `nil` reads the full corpus.
    private let allDrawers: @Sendable (Int?) async throws -> [Drawer]
    /// The estate's learned references.
    private let recallLearnedReferences: @Sendable () async throws -> [LearnedReference]
    /// Active `qid_pending` drawers, up to the given row count.
    private let readQidPendingDrawers: @Sendable (Int) async throws -> [Drawer]
    /// The estate's unified audit log snapshot.
    private let readAuditLog: @Sendable () async throws -> UnifiedAuditLog

    /// Construct an adapter over the addressed estate.
    ///
    /// - Parameters:
    ///   - handle: the estate to read from.
    ///   - kit: the GeniusLocusKit actor that owns the estate registry.
    public init(handle: EstateHandle, kit: GeniusLocusKit) {
        self.init(
            allDrawers: { limit in try await kit.allDrawers(in: handle, limit: limit) },
            recallLearnedReferences: { try await kit.recallLearnedReferences(handle) },
            qidPendingDrawers: { limit in try await kit.qidPendingDrawers(in: handle, limit: limit) },
            currentAuditLog: { try await kit.currentAuditLog(in: handle) })
    }

    /// Construct an adapter over the given estate reads. The public
    /// `init(handle:kit:)` binds them to `GeniusLocusKit.allDrawers(in:limit:)`,
    /// `recallLearnedReferences(_:)`, `qidPendingDrawers(in:limit:)` and
    /// `currentAuditLog(in:)`; tests pass fakes so the filtering and drift
    /// mapping run with no estate.
    ///
    /// - Parameters:
    ///   - allDrawers: every drawer, tombstoned included, capped at the given
    ///     row count, or the full corpus for `nil`. The bounded reads pass
    ///     `maintenanceScanCap`; `allActiveDrawers()` passes `nil`.
    ///   - recallLearnedReferences: the learned references the estate returns;
    ///     `learnedReferences()` drops any tombstoned ones.
    ///   - qidPendingDrawers: active `qid_pending` drawers, capped at the
    ///     given row count.
    ///   - currentAuditLog: the unified audit log snapshot.
    init(
        allDrawers: @escaping @Sendable (Int?) async throws -> [Drawer],
        recallLearnedReferences: @escaping @Sendable () async throws -> [LearnedReference],
        qidPendingDrawers: @escaping @Sendable (Int) async throws -> [Drawer],
        currentAuditLog: @escaping @Sendable () async throws -> UnifiedAuditLog
    ) {
        self.allDrawers = allDrawers
        self.recallLearnedReferences = recallLearnedReferences
        self.readQidPendingDrawers = qidPendingDrawers
        self.readAuditLog = currentAuditLog
    }

    // MARK: - MaintenanceSubstrateReader

    /// Non-tombstoned Cluster-A drawers among the first `maintenanceScanCap`
    /// rows, for the decay scan and the Step 5.9 node-invariant check.
    ///
    /// "Active" means not tombstoned (`tombstonedAt == nil`) and in Cluster A
    /// (`state.isClusterA`: active, pending, contested, or accepted). The cap
    /// is applied at the storage tier before this filter, so the result can
    /// hold fewer than 512 rows.
    /// B-10a: internal read, no trace_limit set.
    public func activeDrawers() async throws -> [Drawer] {
        try await allDrawers(Self.maintenanceScanCap).filter(Self.isActive)
    }

    /// Every non-tombstoned Cluster-A drawer in the estate, unbounded, for the
    /// I-3 forbidden-combination scan (NEURONKIT_SPEC § 5 B-4a). Reads the full
    /// corpus, tombstoned rows included, and filters as `activeDrawers()` does.
    /// B-10a: internal read, no trace_limit set.
    public func allActiveDrawers() async throws -> [Drawer] {
        try await allDrawers(nil).filter(Self.isActive)
    }

    /// Not tombstoned and in Cluster A.
    private static func isActive(_ drawer: Drawer) -> Bool {
        drawer.tombstonedAt == nil && drawer.state.isClusterA
    }

    /// Tombstoned drawers (`tombstonedAt != nil`) across the estate.
    ///
    /// Used by the tombstone/expunge-candidate scan to find rows past the
    /// grace window. Uses the same bounded `allDrawers(in:limit:)` scan as
    /// `activeDrawers()`.
    /// B-10a: internal read, no trace_limit set.
    public func tombstonedDrawers() async throws -> [Drawer] {
        try await allDrawers(Self.maintenanceScanCap).filter { $0.tombstonedAt != nil }
    }

    /// Learned-reference observations for the byReference-validity scan.
    ///
    /// Reads all non-tombstoned `LearnedReference` rows from the estate via
    /// `GeniusLocusKit.recallLearnedReferences(_:)` and maps each reference's
    /// `driftSeverity` (bits 6–11 of `operationalBitmap`, cookbook § 2.4) to a
    /// drift fraction in `[0, 1]`:
    ///
    ///   - `.none`     → 0.0  (below default threshold — no proposal)
    ///   - `.minor`    → 0.25 (at default threshold → proposal emitted)
    ///   - `.major`    → 0.50
    ///   - `.critical` → 1.0
    ///
    /// The `referenceRowID` is the reference's stable row id, used as the
    /// proposal target so the human can locate the drifted reference.
    /// Tombstoned references are excluded — they are no longer active.
    public func learnedReferences() async throws -> [LearnedReferenceObservation] {
        try await recallLearnedReferences()
            .filter { $0.tombstonedAt == nil }
            .map { lr in
                LearnedReferenceObservation(
                    referenceRowID: lr.id,
                    sourceDriftFraction: driftFractionForSeverity(lr.driftSeverity)
                )
            }
    }

    /// Active drawers with enrichment-status `qid_pending`, bounded to
    /// `limit` rows (B-10a: internal read, no trace). Scans the full
    /// drawer corpus at the GLK tier — `limit` caps the output count,
    /// not the scan cost.
    ///
    /// Delegates to `GeniusLocusKit.qidPendingDrawers(in:limit:)`, which
    /// filters the full drawer corpus to non-tombstoned Cluster-A rows with
    /// enrichment-status == `.qidPending` (provenance bits 36-41 == 1,
    /// cookbook §2.5) and truncates to `limit`.
    public func qidPendingDrawers(limit: Int) async throws -> [Drawer] {
        try await readQidPendingDrawers(limit)
    }

    /// The current unified audit log, fed from the estate's LocusKit audit
    /// trail and returned as a value-type snapshot.
    ///
    /// Delegates to `GeniusLocusKit.currentAuditLog(in:)`, which delegates to
    /// `auditLog(for:)` — a single bounded SQL query against
    /// `_storagekit_audit`. `AuditChainVerifier.verify`
    /// consumes the returned snapshot in the daemon's audit-integrity monitor
    /// (§ 9 C-4); the snapshot's `rejectedEntryCount` feeds the same monitor's
    /// ingress-rejection alert.
    public func currentAuditLog() async throws -> UnifiedAuditLog {
        try await readAuditLog()
    }

    // MARK: - Pure helpers

    /// Map a `DriftSeverity` to a drift fraction in `[0, 1]`.
    ///
    /// The mapping is anchored at the default policy threshold (0.25) so that
    /// `.minor` severity exactly triggers a proposal with the default policy —
    /// matching the spec's intent that Minor is actionable.
    private func driftFractionForSeverity(_ severity: DriftSeverity) -> Float {
        switch severity {
        case .none:     return 0.0
        case .minor:    return 0.25
        case .major:    return 0.50
        case .critical: return 1.0
        }
    }
}
