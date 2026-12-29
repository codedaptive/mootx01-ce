import ConvergenceKit
import CryptoKit
import Foundation
import Testing

@testable import ConvergenceKitAppleSecurity

@Suite("SecretSync recovery custody")
struct SecretSyncRecoveryCustodyTests {
  @Test("enrollment reveals once, confirms completely, stages once, and activates")
  func enrollmentLifecycle() async throws {
    let fixture = U6BFixture()
    let custody = fixture.custody()
    let handle = try await custody.beginEnrollment(requestID: fixture.requestID)
    let phrase = try await custody.revealPhrase(for: handle)
    let transcript = try SecretSyncRecoveryKeyCustody.transcript(
      handle: handle,
      branch: .enrollment,
      descriptor: handle.recoveryRecipient
    )
    #expect(transcript.count == 607)
    #expect(
      Data(SHA256.hash(data: transcript))
        == u6Hex("0be535ffd84a0d8cec8412736bdd817bcd90cf0d432318dd060001a98d7697af")
    )
    #expect(phrase.split(separator: " ").count == 24)
    await #expect(throws: SecretSyncRecoveryError.alreadyConsumed) {
      _ = try await custody.revealPhrase(for: handle)
    }
    let confirmation = try await custody.confirm(handle, phrase: phrase)
    let request = try RecoveryEnrollmentRequest(
      requestID: handle.requestID,
      recoveryRecipient: handle.recoveryRecipient,
      blindConfirmation: confirmation
    )
    let output = try await custody.stageEnrollment(request)
    #expect(output.requestID == fixture.requestID)
    #expect(
      try await custody.globalRecoveryRecipient()
        == handle.recoveryRecipient
    )
    #expect(await custody.cancel(handle) == .tooLate)
    await #expect(throws: SecretSyncRecoveryError.alreadyConsumed) {
      _ = try await custody.stageEnrollment(request)
    }
  }

  @Test("cancellation after confirmation prevents staging")
  func cancelAfterConfirmation() async throws {
    let fixture = U6BFixture()
    let custody = fixture.custody()
    let handle = try await custody.beginEnrollment(requestID: fixture.requestID)
    let phrase = try await custody.revealPhrase(for: handle)
    let evidence = try await custody.confirm(handle, phrase: phrase)
    #expect(await custody.cancel(handle) == .cancelled)
    let request = try RecoveryEnrollmentRequest(
      requestID: handle.requestID,
      recoveryRecipient: handle.recoveryRecipient,
      blindConfirmation: evidence
    )
    await #expect(throws: SecretSyncRecoveryError.cancelled) {
      _ = try await custody.stageEnrollment(request)
    }
  }

  @Test("wrong, partial, cancelled, and restarted confirmation fail closed")
  func confirmationFailures() async throws {
    let fixture = U6BFixture()
    let custody = fixture.custody()
    let handle = try await custody.beginEnrollment(requestID: fixture.requestID)
    let phrase = try await custody.revealPhrase(for: handle)
    await #expect(throws: SecretSyncRecoveryError.invalidConfirmation) {
      _ = try await custody.confirm(handle, phrase: phrase + " abandon")
    }
    #expect(await custody.cancel(handle) == .cancelled)
    await #expect(throws: SecretSyncRecoveryError.cancelled) {
      _ = try await custody.confirm(handle, phrase: phrase)
    }

    let live = fixture.custody(offset: 10)
    let liveHandle = try await live.beginEnrollment(requestID: fixture.requestID)
    let livePhrase = try await live.revealPhrase(for: liveHandle)
    let evidence = try await live.confirm(liveHandle, phrase: livePhrase)
    let restarted = fixture.custody(offset: 20)
    let request = try RecoveryEnrollmentRequest(
      requestID: liveHandle.requestID,
      recoveryRecipient: liveHandle.recoveryRecipient,
      blindConfirmation: evidence
    )
    await #expect(throws: SecretSyncRecoveryError.missingCeremony) {
      _ = try await restarted.stageEnrollment(request)
    }
  }

  @Test("confirmation evidence is the exact four-field public frame")
  func publicEvidenceFrame() async throws {
    let fixture = U6BFixture()
    let custody = fixture.custody()
    let handle = try await custody.beginEnrollment(requestID: fixture.requestID)
    let phrase = try await custody.revealPhrase(for: handle)
    let evidence = try await custody.confirm(handle, phrase: phrase)
    let fields = try SecretSyncRecoveryFrame.decode(evidence.evidenceBytes)
    #expect(fields.map(\.tag) == [1, 2, 3, 4])
    #expect(
      String(data: fields[0].value, encoding: .utf8)
        == "mootx01.secret-recovery.confirmation-evidence.v1"
    )
    #expect(fields[1].value == SecretSyncRecoveryFrame.uuid(handle.sessionID))
    #expect(fields[2].value == SecretSyncRecoveryFrame.uuid(handle.tokenID))
    #expect(fields[3].value.count == 32)
    #expect(evidence.evidenceBytes.range(of: phrase.data(using: .utf8)!) == nil)
  }
}
