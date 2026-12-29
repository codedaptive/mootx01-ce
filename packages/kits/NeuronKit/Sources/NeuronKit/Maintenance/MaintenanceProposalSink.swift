// MaintenanceProposalSink.swift
//
// The maintenance daemon's write seam, beside the read seam in MaintenanceSeams.swift.

import Foundation
import GeniusLocusKit

// MARK: - Write seam

/// Write surface the maintenance daemon emits through (NEURONKIT_SPEC
/// § 4 I-1). This is the daemon's ONLY write path. It exposes exactly three
/// operations — emit a proposal, record the cycle diary entry, and update
/// enrichment status — and
/// deliberately has NO remediation method (no expunge, no withdraw, no
/// general-purpose mutate). That absence is how never-remediate (NEURONKIT_SPEC § 5 B-2) is
/// enforced structurally: the daemon cannot remediate because nothing it
/// can reach applies a remediation. Enrichment-status housekeeping is
/// separate from remediation, just as dreamed-tunnel retirement is from creation.
///
/// `EstateMaintenanceSink` is the production adapter; it implements
/// `propose(_:now:)` by forwarding to the estate handle's `propose` verb, or
/// its `proposeSystemState` verb for a system-state target (the legal B-1
/// write paths), `recordCycleDiary(_:now:)` by forwarding
/// to `addDiaryEntry`, and `updateEnrichmentStatus(_:newProvenance:now:)` by
/// forwarding to `GeniusLocusKit.updateEnrichmentStatus(in:rowID:…)`.
public protocol MaintenanceProposalSink: Sendable {

    /// Emit a remediation proposal. Maps to the estate `propose` or
    /// `proposeSystemState` verb in production. The daemon proposes; the
    /// human confirms via the verb surface. The daemon never applies the
    /// change itself.
    ///
    /// Throws when the estate refuses the proposal or the write fails.
    /// `now` is the caller-supplied timestamp: it stamps the stored proposal
    /// row of both kinds, and a system-state proposal's id.
    func propose(_ frame: ProposeFrame, now: Date) async throws

    /// Record exactly one diary entry summarising the cycle (NEURONKIT_SPEC § 5 B-4a). `now` is
    /// the caller's cycle instant, passed to the estate's diary write.
    func recordCycleDiary(_ entry: DiaryEntry, now: Date) async throws

    /// Update a drawer's provenance bitmap after a QID-pending retry
    /// (NEURONKIT_SPEC § 5 B-4a). The caller supplies the
    /// new full provenance value with the enrichment-status field
    /// (bits 36-41) set to qidCompleted on a resolved retry or qidProposed
    /// after filing an unresolved retry's enrichment proposal. Routes through
    /// `GeniusLocusKit.updateEnrichmentStatus(in:rowID:…)`, which calls
    /// `Estate.mutateProvenance` and writes an audit row atomically.
    ///
    /// Determinism: `now` is the caller-supplied timestamp.
    func updateEnrichmentStatus(
        rowID: RowID,
        newProvenance: Int64,
        now: Date
    ) async throws
}
