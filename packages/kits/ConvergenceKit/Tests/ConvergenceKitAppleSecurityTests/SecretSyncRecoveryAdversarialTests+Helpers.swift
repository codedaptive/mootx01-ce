import ConvergenceKit
import Foundation

@testable import ConvergenceKitAppleSecurity

extension SecretSyncRecoveryAdversarialTests {
  func frameWithoutSorting(tags: [UInt16]) throws -> Data {
    var bytes = SecretSyncRecoveryFrame.uint16(UInt16(tags.count))
    for tag in tags {
      bytes.append(SecretSyncRecoveryFrame.uint16(tag))
      bytes.append(SecretSyncRecoveryFrame.uint32(1))
      bytes.append(0)
    }
    return bytes
  }

  func descriptor(
    _ original: RecoveryRecipientDescriptor,
    agreementID: Data? = nil,
    agreementPublic: Data? = nil,
    authorizationID: Data? = nil,
    authorizationPublic: Data? = nil
  ) throws -> RecoveryRecipientDescriptor {
    try RecoveryRecipientDescriptor(
      recoveryRecipientID: original.recoveryRecipientID,
      keyAgreementPublicKey: KeyAgreementPublicKeyDescriptor(
        algorithmIdentifier: original.keyAgreementPublicKey.algorithmIdentifier,
        keyIdentifier: agreementID ?? original.keyAgreementPublicKey.keyIdentifier,
        publicKeyBytes: agreementPublic ?? original.keyAgreementPublicKey.publicKeyBytes
      ),
      authorizationSigningPublicKey: SigningPublicKeyDescriptor(
        algorithmIdentifier: original.authorizationSigningPublicKey.algorithmIdentifier,
        keyIdentifier: authorizationID ?? original.authorizationSigningPublicKey.keyIdentifier,
        publicKeyBytes: authorizationPublic ?? original.authorizationSigningPublicKey.publicKeyBytes
      )
    )
  }

  func flipped(_ data: Data) -> Data {
    var data = data
    data[data.count - 1] ^= 1
    return data
  }

  func freshness(
    _ original: SecretBootstrapFreshnessCommitment,
    scopeID: SecretScopeID? = nil,
    epoch: UInt64? = nil,
    head: SecretRecordDigest? = nil,
    policy: SecretRecordDigest? = nil
  ) throws -> SecretBootstrapFreshnessCommitment {
    try SecretBootstrapFreshnessCommitment(
      scopeID: scopeID ?? original.scopeID,
      latestPolicyEpoch: epoch ?? original.latestPolicyEpoch,
      headCommitDigest: head ?? original.headCommitDigest,
      policyDigest: policy ?? original.policyDigest
    )
  }

  func enroll(
    _ custody: SecretSyncRecoveryKeyCustody,
    fixture: U6BFixture
  ) async throws -> RecoveryRecipientDescriptor {
    let handle = try await custody.beginEnrollment(requestID: fixture.requestID)
    let phrase = try await custody.revealPhrase(for: handle)
    let evidence = try await custody.confirm(handle, phrase: phrase)
    _ = try await custody.stageEnrollment(
      RecoveryEnrollmentRequest(
        requestID: handle.requestID,
        recoveryRecipient: handle.recoveryRecipient,
        blindConfirmation: evidence
      )
    )
    return handle.recoveryRecipient
  }
}
