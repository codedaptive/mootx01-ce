import Foundation

/// Custody seam for the one global break-glass recovery recipient.
///
/// Rotation and break-glass require the existing independent freshness-anchor
/// seam; local storage alone cannot satisfy those parameters.
public protocol SecretSyncRecoveryRecipientCustody: Sendable {
    func globalRecoveryRecipient() async throws -> RecoveryRecipientDescriptor?

    func stageEnrollment(
        _ request: RecoveryEnrollmentRequest
    ) async throws -> RecoveryOperationEvidence

    func stageRotation(
        _ request: RecoveryRotationRequest,
        freshnessAnchor: any ExternalBootstrapFreshnessAnchor
    ) async throws -> RecoveryOperationEvidence

    func stageBreakGlass(
        _ request: BreakGlassRecoveryRequest,
        freshnessAnchor: any ExternalBootstrapFreshnessAnchor
    ) async throws -> RecoveryOperationEvidence
}
