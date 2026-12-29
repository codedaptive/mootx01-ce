// MaintenanceCycleReport.swift
//
// The report of one maintenance cycle, beside the seams in MaintenanceSeams.swift.

import Foundation
import GeniusLocusKit

// MARK: - Cycle report

/// What one maintenance cycle did. Returned by `triggerMaintenanceCycle`
/// and `pump` so callers (and conformance tests) can inspect the cycle
/// without reading the substrate back. Mirrors `DreamingCycleReport`.
public struct MaintenanceCycleReport: Sendable, Equatable {

    /// The `now` the cycle ran at.
    public let tickedAt: Date

    /// Whether the audit chain was verified this cycle (the audit-check
    /// interval had elapsed, or this was the first run).
    public let auditChecked: Bool

    /// The audit-chain integrity report, when the chain was checked this
    /// cycle; `nil` when the audit-check interval had not yet elapsed.
    public let auditReport: AuditChainReport?

    /// Proposals emitted this cycle, in emission order, across all scan
    /// categories, the forbidden-combination scan and the audit-integrity monitor.
    public let proposalsEmitted: [ProposeFrame]

    /// Active drawers that crossed the decay window this cycle.
    public let decayCandidates: Int

    /// Tombstoned drawers past the expunge grace window this cycle.
    public let tombstoneCandidates: Int

    /// byReference-drift observations at or above threshold this cycle.
    public let byReferenceDrifts: Int

    /// Candidates suppressed because an identical proposal was already
    /// emitted in a prior cycle (B-4 idempotency).
    public let suppressedDuplicates: Int

    /// The single diary entry written this cycle.
    public let diaryEntry: DiaryEntry

    // MARK: - QID-pending retry telemetry

    /// Number of drawers with enrichment-status `qid_pending` that the
    /// daemon attempted to retry this cycle (the retry batch size, capped
    /// at `QID_RETRY_SCAN_CAP`). Emitted as the
    /// `neuronkit.enrichment.qid_retry` counter.
    public let qidRetried: Int

    /// Number of retried drawers for which Q-ID resolution succeeded this
    /// cycle (enrichment status flipped to `qid_completed`). Emitted as
    /// the `neuronkit.enrichment.qid_resolved` counter.
    public let qidResolved: Int

    /// Number of retried drawers that deterministic re-inference could not
    /// resolve this cycle and for which the daemon therefore filed an
    /// enrichment proposal and flipped the status to the terminal
    /// in-workflow state `qid_proposed`. These leave the retry backlog.
    /// Emitted as the `neuronkit.enrichment.qid_proposed` counter.
    public let qidProposed: Int

    /// Number of retried drawers that remain `qid_pending` after this cycle
    /// SOLELY because the substrate write failed (a real runtime failure) —
    /// never a deterministic re-inference miss, which terminates as
    /// `qid_proposed`. Emitted as the
    /// `neuronkit.enrichment.qid_still_pending` counter.
    public let qidStillPending: Int

    // MARK: - node-tree invariant verification telemetry

    /// Number of node-tree invariant violations detected this
    /// cycle: drawers with an empty parentNodeId (I-NT-3). Emitted as the
    /// `neuronkit.node_invariant.violations` counter.
    public let nodeInvariantViolations: Int
}
