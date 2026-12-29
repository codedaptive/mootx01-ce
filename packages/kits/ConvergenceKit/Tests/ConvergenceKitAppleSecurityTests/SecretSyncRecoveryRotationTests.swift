import ConvergenceKit
import CryptoKit
import Foundation
import Testing

@testable import ConvergenceKitAppleSecurity

@Suite("SecretSync recovery rotation and break-glass")
struct SecretSyncRecoveryRotationTests {
  @Test("ordinary rotation uses normal evidence and replaces active custody")
  func ordinaryRotation() async throws {
    let fixture = U6BFixture()
    let custody = fixture.custody()
    let enrolled = try await enroll(custody, fixture: fixture)
    let handle = try await custody.beginRotation(
      requestID: UUID(uuidString: "50000000-0000-0000-0000-000000000005")!,
      scopeID: fixture.scopeID,
      currentRecoveryRecipientID: enrolled.recoveryRecipientID,
      currentGenerationID: fixture.currentGenerationID,
      replacementGenerationID: fixture.replacementGenerationID,
      expectedFreshnessCommitment: fixture.freshness
    )
    let phrase = try await custody.revealPhrase(for: handle)
    let rotationBranch = SecretSyncRecoveryBranch.rotation(
      scopeID: fixture.scopeID,
      currentRecoveryRecipientID: enrolled.recoveryRecipientID,
      currentGenerationID: fixture.currentGenerationID,
      replacementGenerationID: fixture.replacementGenerationID,
      freshness: fixture.freshness
    )
    let transcript = try SecretSyncRecoveryKeyCustody.transcript(
      handle: handle,
      branch: rotationBranch,
      descriptor: handle.recoveryRecipient
    )
    #expect(transcript.count == 813)
    #expect(
      Data(SHA256.hash(data: transcript))
        == u6Hex("d12cd9c9708313efb5af9ac63d2d17bf0963d00ebf2e89a0ab4cdb863f8c50fd")
    )
    let confirmation = try await custody.confirm(handle, phrase: phrase)
    let request = try RecoveryRotationRequest(
      requestID: handle.requestID,
      scopeID: fixture.scopeID,
      currentRecoveryRecipientID: enrolled.recoveryRecipientID,
      replacementRecoveryRecipient: handle.recoveryRecipient,
      currentGenerationID: fixture.currentGenerationID,
      replacementGenerationID: fixture.replacementGenerationID,
      expectedFreshnessCommitment: fixture.freshness,
      blindConfirmation: confirmation
    )
    let output = try await custody.stageRotation(
      request,
      freshnessAnchor: U6BFreshnessAnchor(commitment: fixture.freshness)
    )
    let outputFields = try SecretSyncRecoveryFrame.decode(output.evidenceBytes)
    #expect(outputFields.map(\.tag) == [1, 2, 3, 4, 5])
    #expect(try await custody.globalRecoveryRecipient() == handle.recoveryRecipient)
  }

  @Test("stale external freshness rejects without consuming confirmation")
  func staleFreshness() async throws {
    let fixture = U6BFixture()
    let custody = fixture.custody()
    let current = try await enroll(custody, fixture: fixture)
    let handle = try await custody.beginRotation(
      requestID: UUID(),
      scopeID: fixture.scopeID,
      currentRecoveryRecipientID: current.recoveryRecipientID,
      currentGenerationID: fixture.currentGenerationID,
      replacementGenerationID: fixture.replacementGenerationID,
      expectedFreshnessCommitment: fixture.freshness
    )
    let phrase = try await custody.revealPhrase(for: handle)
    let confirmation = try await custody.confirm(handle, phrase: phrase)
    let request = try RecoveryRotationRequest(
      requestID: handle.requestID,
      scopeID: fixture.scopeID,
      currentRecoveryRecipientID: current.recoveryRecipientID,
      replacementRecoveryRecipient: handle.recoveryRecipient,
      currentGenerationID: fixture.currentGenerationID,
      replacementGenerationID: fixture.replacementGenerationID,
      expectedFreshnessCommitment: fixture.freshness,
      blindConfirmation: confirmation
    )
    let stale = try SecretBootstrapFreshnessCommitment(
      scopeID: fixture.scopeID,
      latestPolicyEpoch: 10,
      headCommitDigest: fixture.freshness.headCommitDigest,
      policyDigest: fixture.freshness.policyDigest
    )
    await #expect(throws: SecretSyncRecoveryError.freshnessMismatch) {
      _ = try await custody.stageRotation(
        request,
        freshnessAnchor: U6BFreshnessAnchor(commitment: stale)
      )
    }
    _ = try await custody.stageRotation(
      request,
      freshnessAnchor: U6BFreshnessAnchor(commitment: fixture.freshness)
    )
  }
}
