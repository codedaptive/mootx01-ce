import Foundation

/// CONTRACT-06: The daemon's response to a plan-import request.
///
/// `planned` carries a full TransferPlan including `executionPermitted`.
/// `failed` surfaces a system failure — execution must not proceed.
/// The model must clear any stale plan on `.failed` so stale gates cannot pass.
public enum ImportPlanOutcome: Sendable, Equatable {
    /// The daemon produced a plan. Check `plan.executionPermitted` before executing.
    case planned(TransferPlan)
    /// Planning failed for a system reason. No plan is available for execution.
    case failed(reason: String)
}
