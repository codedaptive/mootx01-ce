import Foundation

// MARK: - LANServingPolicy

/// CONTRACT-07: The daemon's current policy for LAN serving eligibility.
///
/// Requirement 5 (verbatim): "Policy-ineligible material is shown as excluded,
/// not silently included." The model never merges `ineligibleCount` into
/// `eligibleCount`. Both values must be surfaced independently.
///
/// Requirement 2: the policy and eligible record count are readable before
/// serving is started.
public struct LANServingPolicy: Sendable, Equatable {
    /// Records currently eligible for LAN serving per daemon evaluation.
    public let eligibleCount: Int
    /// Records excluded by sensitivity, exportability, or LAN policy.
    /// Must be surfaced as excluded — never added to `eligibleCount`.
    public let ineligibleCount: Int
    /// Daemon-supplied human-readable description of policy constraints.
    public let policyDescription: String

    public init(
        eligibleCount: Int,
        ineligibleCount: Int,
        policyDescription: String
    ) {
        self.eligibleCount = eligibleCount
        self.ineligibleCount = ineligibleCount
        self.policyDescription = policyDescription
    }
}
