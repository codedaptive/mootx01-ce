import Foundation

/// CONTRACT-06: The daemon's plan for an import or export operation.
/// Produced before any estate mutation or data leaving the estate.
///
/// PLAN-BEFORE-MUTATION: `executionPermitted` is the structural execution gate.
/// The model must not call executeImport/executeExport unless it holds a plan
/// with `executionPermitted == true`. A plan with executionPermitted == false
/// (unrecognized format, policy refusal, permission loss, etc.) must yield
/// zero execute-port calls.
///
/// Requirement 3: all six fields — format, candidates, conflicts, invalid,
/// policy exclusions, and estimated effect — must be surfaced by the view.
///
/// Policy-ineligible content discipline (requirement 4 / CONTRACT-06):
/// `policyExclusionCount` is NEVER added to `estimatedTransferCount`. The
/// plan carries separate counts so the view cannot accidentally include
/// excluded records in the transfer estimate.
public struct TransferPlan: Sendable, Equatable {
    /// The format the daemon detected and evaluated.
    public let format: TransferFormatDescriptor
    /// Total records the daemon found as transfer candidates before filtering.
    public let candidateCount: Int
    /// Records that conflict with existing estate state.
    public let conflictCount: Int
    /// Records the daemon found malformed or unparseable.
    public let invalidCount: Int
    /// Records excluded by privacy policy, sensitivity, or exportability rules.
    /// Must be surfaced as excluded — NEVER added to estimatedTransferCount
    /// (requirement 4 / policy-ineligible discipline).
    public let policyExclusionCount: Int
    /// Records the daemon estimates will be successfully transferred.
    /// This count does NOT include policyExclusionCount — they are structurally
    /// separate to enforce the policy-ineligible content discipline.
    public let estimatedTransferCount: Int
    /// True only when the daemon grants permission to execute.
    /// The structural PLAN-BEFORE-MUTATION gate: false → zero execute calls.
    public let executionPermitted: Bool
    /// Opaque daemon-issued token, passed back at execution to prove plan
    /// provenance. Prevents execution against a stale or synthetic plan.
    public let planToken: String

    public init(
        format: TransferFormatDescriptor,
        candidateCount: Int,
        conflictCount: Int,
        invalidCount: Int,
        policyExclusionCount: Int,
        estimatedTransferCount: Int,
        executionPermitted: Bool,
        planToken: String
    ) {
        self.format = format
        self.candidateCount = candidateCount
        self.conflictCount = conflictCount
        self.invalidCount = invalidCount
        self.policyExclusionCount = policyExclusionCount
        self.estimatedTransferCount = estimatedTransferCount
        self.executionPermitted = executionPermitted
        self.planToken = planToken
    }
}
