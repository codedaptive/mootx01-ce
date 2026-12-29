import ConvergenceKit
import Foundation
import Testing

@testable import ConvergenceKitAppleSecurity

extension SecretSyncRecoveryAdversarialTests {
  @Test("rotation binds scope, current ID, both generations, and every freshness field")
  func rotationSemanticMutations() async throws {
    let fixture = U6BFixture()
    let custody = fixture.custody()
    let current = try await enroll(custody, fixture: fixture)
    let handle = try await custody.beginRotation(
      requestID: UUID(uuidString: "50000000-0000-0000-0000-000000000005")!,
      scopeID: fixture.scopeID,
      currentRecoveryRecipientID: current.recoveryRecipientID,
      currentGenerationID: fixture.currentGenerationID,
      replacementGenerationID: fixture.replacementGenerationID,
      expectedFreshnessCommitment: fixture.freshness
    )
    let phrase = try await custody.revealPhrase(for: handle)
    let evidence = try await custody.confirm(handle, phrase: phrase)
    let otherScope = SecretScopeID(UUID())
    let scopeFreshness = try freshness(fixture.freshness, scopeID: otherScope)
    let epochFreshness = try freshness(
      fixture.freshness,
      epoch: fixture.freshness.latestPolicyEpoch + 1
    )
    let headFreshness = try freshness(
      fixture.freshness,
      head: SecretRecordDigest(bytes: Data(repeating: 0x33, count: 32))
    )
    let policyFreshness = try freshness(
      fixture.freshness,
      policy: SecretRecordDigest(bytes: Data(repeating: 0x44, count: 32))
    )
    let cases: [(
      SecretScopeID,
      UUID,
      SecretGenerationID,
      SecretGenerationID,
      SecretBootstrapFreshnessCommitment
    )] = [
      (otherScope, current.recoveryRecipientID, fixture.currentGenerationID, fixture.replacementGenerationID, scopeFreshness),
      (fixture.scopeID, UUID(), fixture.currentGenerationID, fixture.replacementGenerationID, fixture.freshness),
      (fixture.scopeID, current.recoveryRecipientID, SecretGenerationID(UUID()), fixture.replacementGenerationID, fixture.freshness),
      (fixture.scopeID, current.recoveryRecipientID, fixture.currentGenerationID, SecretGenerationID(UUID()), fixture.freshness),
      (fixture.scopeID, current.recoveryRecipientID, fixture.currentGenerationID, fixture.replacementGenerationID, epochFreshness),
      (fixture.scopeID, current.recoveryRecipientID, fixture.currentGenerationID, fixture.replacementGenerationID, headFreshness),
      (fixture.scopeID, current.recoveryRecipientID, fixture.currentGenerationID, fixture.replacementGenerationID, policyFreshness),
    ]
    for (scope, currentID, currentGeneration, replacementGeneration, freshness) in cases {
      let request = try RecoveryRotationRequest(
        requestID: handle.requestID,
        scopeID: scope,
        currentRecoveryRecipientID: currentID,
        replacementRecoveryRecipient: handle.recoveryRecipient,
        currentGenerationID: currentGeneration,
        replacementGenerationID: replacementGeneration,
        expectedFreshnessCommitment: freshness,
        blindConfirmation: evidence
      )
      await #expect(throws: (any Error).self) {
        _ = try await custody.stageRotation(
          request,
          freshnessAnchor: U6BFreshnessAnchor(commitment: freshness)
        )
      }
    }
  }

  @Test("break-glass binds sealed generation and every freshness field")
  func breakGlassSemanticMutations() async throws {
    let fixture = U6BFixture()
    let custody = fixture.custody()
    let current = try await enroll(custody, fixture: fixture)
    let handle = try await custody.beginBreakGlass(
      requestID: UUID(uuidString: "60000000-0000-0000-0000-000000000006")!,
      scopeID: fixture.scopeID,
      currentRecoveryRecipient: current,
      sealedGenerationID: fixture.currentGenerationID,
      expectedFreshnessCommitment: fixture.freshness
    )
    let phrase = try SecretSyncRecoveryMnemonic(masterSeed: Data(0..<32)).canonicalPhrase
    let evidence = try await custody.confirmBreakGlass(
      handle,
      phrase: phrase,
      intent: makeU6BIntent(fixture: fixture, handle: handle, current: current)
    )
    let freshnessVariants = try [
      freshness(fixture.freshness, epoch: 10),
      freshness(
        fixture.freshness,
        head: SecretRecordDigest(bytes: Data(repeating: 0x33, count: 32))
      ),
      freshness(
        fixture.freshness,
        policy: SecretRecordDigest(bytes: Data(repeating: 0x44, count: 32))
      ),
    ]
    for changed in freshnessVariants {
      let request = try BreakGlassRecoveryRequest(
        requestID: handle.requestID,
        scopeID: fixture.scopeID,
        recoveryRecipientID: current.recoveryRecipientID,
        sealedGenerationID: fixture.currentGenerationID,
        expectedFreshnessCommitment: changed,
        blindConfirmation: evidence
      )
      await #expect(throws: SecretSyncRecoveryError.invalidConfirmation) {
        _ = try await custody.stageBreakGlass(
          request,
          freshnessAnchor: U6BFreshnessAnchor(commitment: changed)
        )
      }
    }
    let wrongGeneration = try BreakGlassRecoveryRequest(
      requestID: handle.requestID,
      scopeID: fixture.scopeID,
      recoveryRecipientID: current.recoveryRecipientID,
      sealedGenerationID: SecretGenerationID(UUID()),
      expectedFreshnessCommitment: fixture.freshness,
      blindConfirmation: evidence
    )
    await #expect(throws: SecretSyncRecoveryError.invalidConfirmation) {
      _ = try await custody.stageBreakGlass(
        wrongGeneration,
        freshnessAnchor: U6BFreshnessAnchor(commitment: fixture.freshness)
      )
    }
  }
}
