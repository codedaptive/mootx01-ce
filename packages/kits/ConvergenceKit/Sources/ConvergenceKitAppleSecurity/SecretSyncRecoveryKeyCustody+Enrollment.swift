import ConvergenceKit
import Foundation

extension SecretSyncRecoveryKeyCustody {
  /// Begins one enrollment ceremony bound to a fresh descriptor and phrase.
  public func beginEnrollment(
    requestID: UUID
  ) throws -> SecretSyncRecoveryConfirmationHandle {
    let created = try makeFreshMaterial()
    return try begin(
      requestID: requestID,
      descriptor: created.material.descriptor,
      branch: .enrollment,
      phrase: created.mnemonic.canonicalPhrase,
      material: created.material
    )
  }

  /// Stages enrollment only after exact live confirmation, consuming first.
  public func stageEnrollment(
    _ request: RecoveryEnrollmentRequest
  ) async throws -> RecoveryOperationEvidence {
    let admitted = try consume(
      evidence: request.blindConfirmation,
      requestID: request.requestID,
      descriptor: request.recoveryRecipient,
      expectedBranch: .enrollment
    )
    let output = try operationEvidenceBuilder(
      .enrollment,
      request.requestID,
      request.recoveryRecipient,
      admitted.commitment,
      nil
    )
    activeMaterial = admitted.material
    return output
  }

  private func makeFreshMaterial() throws -> (
    mnemonic: SecretSyncRecoveryMnemonic,
    material: SecretSyncRecoveryDerivedMaterial
  ) {
    for _ in 0..<32 {
      let mnemonic = try SecretSyncRecoveryMnemonic(
        masterSeed: entropySource()
      )
      do {
        let material = try derivation.derive(
          masterSeed: mnemonic.masterSeed,
          recoveryRecipientID: uuidSource()
        )
        return (mnemonic, material)
      } catch SecretSyncRecoveryError.roleCollision {
        continue
      }
    }
    throw SecretSyncRecoveryError.derivationExhausted
  }
}
