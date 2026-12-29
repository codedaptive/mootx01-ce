import Foundation

// MARK: - LANControlPort  (Portable LAN Controls)
//
// Feature-local presentation port. Lossless projection of CONTRACT-07.
//
// CRITICAL: MootGateway contains an in-process MootLANServer actor. This port
// MUST NOT reference, drive, or import that server runtime. The LAN feature
// renders daemon-confirmed state through this feature-local port only.
//
// The production adapter is DaemonLANControlPort. LANControlModel tests run
// against a fake daemon conformer in CommunityBoundaryTests/LAN/.
//
// FAIL-CLOSED rule (verbatim from the Community 1.1 requirements):
// "When required authority, policy, data, daemon availability, compatibility,
//  or recovery state cannot be proven, the operation does not proceed and does
//  not fall back to a less protected path."
//
// POLICY INTEGRITY (verbatim): "NEVER represent policy-ineligible material as
// shareable." Ineligible counts must be shown as excluded, never merged into
// the eligible count.

// MARK: - LANControlPort

/// Feature-local presentation port for portable LAN controls.
/// Lossless projection of CONTRACT-07.
///
/// CRITICAL: this port MUST NOT drive or import MootGateway's MootLANServer.
/// The production conformer is DaemonLANControlPort.
/// Models receive a conformer through injection — no global/singleton.
///
/// FAIL-CLOSED: when daemon state cannot be proven, the operation does not
/// proceed and does not fall back to a less-protected path.
public protocol LANControlPort: Sendable {

    /// Load the daemon's current LAN serving status.
    ///
    /// An unreachable daemon MUST yield `.blocked`, not `.stopped`. The model
    /// relies on this contract to correctly distinguish a daemon-confirmed stop
    /// from a daemon-unavailable situation (requirement 7).
    func loadServingStatus() async -> LANServingStatus

    /// Load the daemon's current serving policy and eligibility counts.
    ///
    /// The returned policy's `ineligibleCount` must be surfaced as excluded,
    /// never merged into `eligibleCount` (requirement 5).
    func loadServingPolicy() async -> LANServingPolicyLoadOutcome

    /// Request the daemon to start LAN serving.
    ///
    /// Fail-closed: `servingStatus` is advanced to `.active` ONLY on `.started`.
    /// A `.denied` or `.failed` must be surfaced verbatim; no state mutation
    /// implying success may occur. No bypass of policy, sensitivity, or
    /// exportability enforcement (requirement 8).
    func startServing() async -> LANStartOutcome

    /// Request the daemon to stop LAN serving.
    ///
    /// Requirement 7: the model reports `.stopped` ONLY when this method
    /// returns `.stopped`. A system failure must return `.failed` — never
    /// `.stopped` — so the model can surface an accurate failure state.
    func stopServing() async -> LANStopOutcome

    /// Request the daemon to re-evaluate eligibility.
    ///
    /// Requirement 6: the model updates counts only on `.updated`.
    /// A `.refused` or `.failed` must leave the current policy unchanged.
    func refreshEligibility() async -> LANEligibilityUpdateOutcome
}
