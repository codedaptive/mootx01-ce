import Foundation

/// CONTRACT-06: The daemon's response to a plan-export request.
///
/// Requirement 4: the plan's `policyExclusionCount` must never be merged
/// into `estimatedTransferCount` — policy-ineligible records are excluded,
/// not transferred. This is a daemon-side invariant enforced here and
/// verified in the model and view.
public enum ExportPlanOutcome: Sendable, Equatable {
    /// The daemon produced a plan. Check `plan.executionPermitted` before executing.
    case planned(TransferPlan)
    /// Planning failed for a system reason.
    case failed(reason: String)
}
