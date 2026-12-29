import ConvergenceKit
import Foundation
import Testing

@testable import ConvergenceKitAppleSecurity

extension SecretSyncRecoveryAdversarialTests {
  @Test("evidence schema, session, token, commitment, tag, and trailing bytes fail closed")
  func evidenceMutations() async throws {
    let fixture = U6BFixture()
    let custody = fixture.custody()
    let handle = try await custody.beginEnrollment(requestID: fixture.requestID)
    let phrase = try await custody.revealPhrase(for: handle)
    let evidence = try await custody.confirm(handle, phrase: phrase)
    let fields = try SecretSyncRecoveryFrame.decode(evidence.evidenceBytes)
    var changedCommitment = fields[3].value
    changedCommitment[0] ^= 1
    let mutations = try [
      SecretSyncRecoveryFrame.encode([
        .init(tag: 1, value: Data("wrong-schema".utf8)),
        fields[1], fields[2], fields[3],
      ]),
      SecretSyncRecoveryFrame.encode([
        fields[0],
        .init(tag: 2, value: SecretSyncRecoveryFrame.uuid(UUID())),
        fields[2], fields[3],
      ]),
      SecretSyncRecoveryFrame.encode([
        fields[0], fields[1],
        .init(tag: 3, value: SecretSyncRecoveryFrame.uuid(UUID())),
        fields[3],
      ]),
      SecretSyncRecoveryFrame.encode([
        fields[0], fields[1], fields[2],
        .init(tag: 4, value: changedCommitment),
      ]),
      SecretSyncRecoveryFrame.encode([
        fields[0], fields[1], fields[2],
        .init(tag: 5, value: fields[3].value),
      ]),
      evidence.evidenceBytes + Data([0]),
    ]
    for bytes in mutations {
      let altered = try BlindRecoveryConfirmationEvidence(
        recoveryRecipientID: evidence.recoveryRecipientID,
        challengeID: evidence.challengeID,
        evidenceBytes: bytes
      )
      let request = try RecoveryEnrollmentRequest(
        requestID: handle.requestID,
        recoveryRecipient: handle.recoveryRecipient,
        blindConfirmation: altered
      )
      await #expect(throws: (any Error).self) {
        _ = try await custody.stageEnrollment(request)
      }
    }
    _ = try await custody.stageEnrollment(
      RecoveryEnrollmentRequest(
        requestID: handle.requestID,
        recoveryRecipient: handle.recoveryRecipient,
        blindConfirmation: evidence
      )
    )
  }

  @Test("confirmation evidence cannot cross enrollment, rotation, or break-glass")
  func crossBranchUse() async throws {
    let fixture = U6BFixture()
    let custody = fixture.custody()
    let current = try await enroll(custody, fixture: fixture)

    let enrollment = try await custody.beginEnrollment(requestID: UUID())
    let enrollmentPhrase = try await custody.revealPhrase(for: enrollment)
    let enrollmentEvidence = try await custody.confirm(
      enrollment,
      phrase: enrollmentPhrase
    )
    let enrollmentAsRotation = try RecoveryRotationRequest(
      requestID: enrollment.requestID,
      scopeID: fixture.scopeID,
      currentRecoveryRecipientID: current.recoveryRecipientID,
      replacementRecoveryRecipient: enrollment.recoveryRecipient,
      currentGenerationID: fixture.currentGenerationID,
      replacementGenerationID: fixture.replacementGenerationID,
      expectedFreshnessCommitment: fixture.freshness,
      blindConfirmation: enrollmentEvidence
    )
    await #expect(throws: SecretSyncRecoveryError.invalidConfirmation) {
      _ = try await custody.stageRotation(
        enrollmentAsRotation,
        freshnessAnchor: U6BFreshnessAnchor(commitment: fixture.freshness)
      )
    }

    let rotation = try await custody.beginRotation(
      requestID: UUID(),
      scopeID: fixture.scopeID,
      currentRecoveryRecipientID: current.recoveryRecipientID,
      currentGenerationID: fixture.currentGenerationID,
      replacementGenerationID: fixture.replacementGenerationID,
      expectedFreshnessCommitment: fixture.freshness
    )
    let rotationPhrase = try await custody.revealPhrase(for: rotation)
    let rotationEvidence = try await custody.confirm(
      rotation,
      phrase: rotationPhrase
    )
    let rotationAsBreakGlass = try BreakGlassRecoveryRequest(
      requestID: rotation.requestID,
      scopeID: fixture.scopeID,
      recoveryRecipientID: rotation.recoveryRecipient.recoveryRecipientID,
      sealedGenerationID: fixture.currentGenerationID,
      expectedFreshnessCommitment: fixture.freshness,
      blindConfirmation: rotationEvidence
    )
    await #expect(throws: SecretSyncRecoveryError.invalidConfirmation) {
      _ = try await custody.stageBreakGlass(
        rotationAsBreakGlass,
        freshnessAnchor: U6BFreshnessAnchor(commitment: fixture.freshness)
      )
    }

    let breakGlass = try await custody.beginBreakGlass(
      requestID: UUID(),
      scopeID: fixture.scopeID,
      currentRecoveryRecipient: current,
      sealedGenerationID: fixture.currentGenerationID,
      expectedFreshnessCommitment: fixture.freshness
    )
    let currentPhrase = try SecretSyncRecoveryMnemonic(
      masterSeed: Data(0..<32)
    ).canonicalPhrase
    let breakGlassEvidence = try await custody.confirmBreakGlass(
      breakGlass,
      phrase: currentPhrase,
      intent: makeU6BIntent(
        fixture: fixture,
        handle: breakGlass,
        current: current
      )
    )
    let breakGlassAsRotation = try RecoveryRotationRequest(
      requestID: breakGlass.requestID,
      scopeID: fixture.scopeID,
      currentRecoveryRecipientID: current.recoveryRecipientID,
      replacementRecoveryRecipient: current,
      currentGenerationID: fixture.currentGenerationID,
      replacementGenerationID: fixture.replacementGenerationID,
      expectedFreshnessCommitment: fixture.freshness,
      blindConfirmation: breakGlassEvidence
    )
    await #expect(throws: SecretSyncRecoveryError.invalidConfirmation) {
      _ = try await custody.stageRotation(
        breakGlassAsRotation,
        freshnessAnchor: U6BFreshnessAnchor(commitment: fixture.freshness)
      )
    }
  }
}
