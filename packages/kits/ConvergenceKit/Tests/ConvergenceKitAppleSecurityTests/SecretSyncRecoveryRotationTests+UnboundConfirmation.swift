import ConvergenceKit
import Foundation
import Testing

@testable import ConvergenceKitAppleSecurity

extension SecretSyncRecoveryRotationTests {
  @Test("break-glass cannot be confirmed without binding an intent")
  func breakGlassRefusesUnboundConfirmation() async throws {
    let fixture = U6BFixture()
    let custody = fixture.custody()
    let current = try await enroll(custody, fixture: fixture)
    let handle = try await custody.beginBreakGlass(
      requestID: UUID(uuidString: "69000000-0000-0000-0000-000000000006")!,
      scopeID: fixture.scopeID,
      currentRecoveryRecipient: current,
      sealedGenerationID: fixture.currentGenerationID,
      expectedFreshnessCommitment: fixture.freshness
    )
    let phrase = try SecretSyncRecoveryMnemonic(
      masterSeed: Data(0..<32)
    ).canonicalPhrase
    // There is no intent-free way to confirm a break-glass ceremony, so an
    // unbound confirmation cannot be produced and then laundered onto either
    // stage path.
    await #expect(throws: SecretSyncRecoveryError.invalidConfirmation) {
      _ = try await custody.confirm(handle, phrase: phrase)
    }
    // Nor can the break-glass entry point admit a ceremony of another branch.
    let enrollment = try await custody.beginEnrollment(requestID: UUID())
    let enrollmentPhrase = try await custody.revealPhrase(for: enrollment)
    await #expect(throws: SecretSyncRecoveryError.invalidConfirmation) {
      _ = try await custody.confirmBreakGlass(
        enrollment,
        phrase: enrollmentPhrase,
        intent: makeU6BIntent(
          fixture: fixture,
          handle: handle,
          current: current
        )
      )
    }
    // The refused confirmation did not spend the ceremony: it still confirms
    // and stages normally once an intent is bound to it.
    let intent = try makeU6BIntent(
      fixture: fixture,
      handle: handle,
      current: current
    )
    let confirmation = try await custody.confirmBreakGlass(
      handle,
      phrase: phrase,
      intent: intent
    )
    let request = try BreakGlassRecoveryRequest(
      requestID: handle.requestID,
      scopeID: fixture.scopeID,
      recoveryRecipientID: current.recoveryRecipientID,
      sealedGenerationID: fixture.currentGenerationID,
      expectedFreshnessCommitment: fixture.freshness,
      blindConfirmation: confirmation
    )
    let evidence = try await custody.stageBreakGlassAuthorization(
      request,
      intent: intent,
      freshnessAnchor: U6BFreshnessAnchor(commitment: fixture.freshness)
    )
    #expect(evidence.intent == intent)
  }
}
