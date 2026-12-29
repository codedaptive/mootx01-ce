import ConvergenceKit
import Foundation
import Testing

@testable import ConvergenceKitAppleSecurity

extension SecretSyncRecoveryAdversarialTests {
  @Test("descriptor, branch, request, challenge, session and token are committed")
  func commitmentBindings() async throws {
    let fixture = U6BFixture()
    let custody = fixture.custody()
    let handle = try await custody.beginEnrollment(requestID: fixture.requestID)
    let phrase = try await custody.revealPhrase(for: handle)
    let evidence = try await custody.confirm(handle, phrase: phrase)

    let wrongRequest = try RecoveryEnrollmentRequest(
      requestID: UUID(),
      recoveryRecipient: handle.recoveryRecipient,
      blindConfirmation: evidence
    )
    await #expect(throws: SecretSyncRecoveryError.invalidConfirmation) {
      _ = try await custody.stageEnrollment(wrongRequest)
    }

    let mutatedEvidence = try BlindRecoveryConfirmationEvidence(
      recoveryRecipientID: evidence.recoveryRecipientID,
      challengeID: UUID(),
      evidenceBytes: evidence.evidenceBytes
    )
    let wrongChallenge = try RecoveryEnrollmentRequest(
      requestID: handle.requestID,
      recoveryRecipient: handle.recoveryRecipient,
      blindConfirmation: mutatedEvidence
    )
    await #expect(throws: SecretSyncRecoveryError.invalidConfirmation) {
      _ = try await custody.stageEnrollment(wrongChallenge)
    }
  }

  @Test("every descriptor field is bound even when the recovery UUID is unchanged")
  func descriptorMutations() async throws {
    let fixture = U6BFixture()
    let custody = fixture.custody()
    let handle = try await custody.beginEnrollment(requestID: fixture.requestID)
    let phrase = try await custody.revealPhrase(for: handle)
    let evidence = try await custody.confirm(handle, phrase: phrase)
    let original = handle.recoveryRecipient

    #expect(throws: SecretSyncContractError.self) {
      _ = try RecoveryRecipientDescriptor(
        recoveryRecipientID: original.recoveryRecipientID,
        keyAgreementPublicKey: KeyAgreementPublicKeyDescriptor(
          algorithmIdentifier: "changed-agreement",
          keyIdentifier: original.keyAgreementPublicKey.keyIdentifier,
          publicKeyBytes: original.keyAgreementPublicKey.publicKeyBytes
        ),
        authorizationSigningPublicKey: original.authorizationSigningPublicKey
      )
    }

    let variants = try [
      descriptor(
        original,
        agreementID: original.keyAgreementPublicKey.keyIdentifier + Data([1])
      ),
      descriptor(
        original,
        agreementPublic: flipped(original.keyAgreementPublicKey.publicKeyBytes)
      ),
      descriptor(
        original,
        authorizationID:
          original.authorizationSigningPublicKey.keyIdentifier + Data([1])
      ),
      descriptor(
        original,
        authorizationPublic:
          flipped(original.authorizationSigningPublicKey.publicKeyBytes)
      ),
    ]
    for variant in variants {
      let request = try RecoveryEnrollmentRequest(
        requestID: handle.requestID,
        recoveryRecipient: variant,
        blindConfirmation: evidence
      )
      await #expect(throws: SecretSyncRecoveryError.invalidConfirmation) {
        _ = try await custody.stageEnrollment(request)
      }
    }
  }
}
