import ConvergenceKit
import Foundation

@testable import ConvergenceKitAppleSecurity

extension SecretSyncRecoveryRotationTests {
  func enroll(
    _ custody: SecretSyncRecoveryKeyCustody,
    fixture: U6BFixture
  ) async throws -> RecoveryRecipientDescriptor {
    let handle = try await custody.beginEnrollment(requestID: fixture.requestID)
    let phrase = try await custody.revealPhrase(for: handle)
    let confirmation = try await custody.confirm(handle, phrase: phrase)
    _ = try await custody.stageEnrollment(
      RecoveryEnrollmentRequest(
        requestID: handle.requestID,
        recoveryRecipient: handle.recoveryRecipient,
        blindConfirmation: confirmation
      )
    )
    return handle.recoveryRecipient
  }

  func confirmedBreakGlass(
    _ custody: SecretSyncRecoveryKeyCustody,
    fixture: U6BFixture,
    current: RecoveryRecipientDescriptor
  ) async throws -> U6BConfirmedBreakGlass {
    let handle = try await custody.beginBreakGlass(
      requestID: UUID(
        uuidString: "68000000-0000-0000-0000-000000000006"
      )!,
      scopeID: fixture.scopeID,
      currentRecoveryRecipient: current,
      sealedGenerationID: fixture.currentGenerationID,
      expectedFreshnessCommitment: fixture.freshness
    )
    let phrase = try SecretSyncRecoveryMnemonic(
      masterSeed: Data(0..<32)
    ).canonicalPhrase
    // The confirmed intent travels with the confirmation so callers stage the
    // intent that was actually bound rather than rebuilding an equal-looking
    // one. Any caller that needs a different intent must confirm a different
    // ceremony.
    let intent = try makeU6BIntent(
      fixture: fixture,
      handle: handle,
      current: current
    )
    return U6BConfirmedBreakGlass(
      handle: handle,
      evidence: try await custody.confirmBreakGlass(
        handle,
        phrase: phrase,
        intent: intent
      ),
      intent: intent
    )
  }

  func breakGlassRequest(
    _ confirmed: U6BConfirmedBreakGlass,
    fixture: U6BFixture,
    current: RecoveryRecipientDescriptor
  ) throws -> BreakGlassRecoveryRequest {
    try BreakGlassRecoveryRequest(
      requestID: confirmed.handle.requestID,
      scopeID: fixture.scopeID,
      recoveryRecipientID: current.recoveryRecipientID,
      sealedGenerationID: fixture.currentGenerationID,
      expectedFreshnessCommitment: fixture.freshness,
      blindConfirmation: confirmed.evidence
    )
  }
}
