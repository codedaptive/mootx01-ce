import ConvergenceKit
import Foundation

extension SecretSyncRecoveryKeyCustody {
  /// Begins an ordinary trusted-device rotation with fresh custody material.
  public func beginRotation(
    requestID: UUID,
    scopeID: SecretScopeID,
    currentRecoveryRecipientID: UUID,
    currentGenerationID: SecretGenerationID,
    replacementGenerationID: SecretGenerationID,
    expectedFreshnessCommitment: SecretBootstrapFreshnessCommitment
  ) throws -> SecretSyncRecoveryConfirmationHandle {
    guard
      let activeMaterial,
      activeMaterial.descriptor.recoveryRecipientID
        == currentRecoveryRecipientID,
      currentGenerationID != replacementGenerationID,
      scopeID == expectedFreshnessCommitment.scopeID
    else {
      throw SecretSyncRecoveryError.invalidConfirmation
    }
    let created = try makeRotationMaterial()
    return try begin(
      requestID: requestID,
      descriptor: created.material.descriptor,
      branch: .rotation(
        scopeID: scopeID,
        currentRecoveryRecipientID: currentRecoveryRecipientID,
        currentGenerationID: currentGenerationID,
        replacementGenerationID: replacementGenerationID,
        freshness: expectedFreshnessCommitment
      ),
      phrase: created.mnemonic.canonicalPhrase,
      material: created.material
    )
  }

  /// Stages ordinary rotation under normal authority and emits no recovery
  /// authorization signature or full-loss graph object.
  public func stageRotation(
    _ request: RecoveryRotationRequest,
    freshnessAnchor: any ExternalBootstrapFreshnessAnchor
  ) async throws -> RecoveryOperationEvidence {
    let latest = try await freshnessAnchor.latestCommitment(
      for: request.scopeID
    )
    guard latest == request.expectedFreshnessCommitment else {
      throw SecretSyncRecoveryError.freshnessMismatch
    }
    let branch = SecretSyncRecoveryBranch.rotation(
      scopeID: request.scopeID,
      currentRecoveryRecipientID: request.currentRecoveryRecipientID,
      currentGenerationID: request.currentGenerationID,
      replacementGenerationID: request.replacementGenerationID,
      freshness: request.expectedFreshnessCommitment
    )
    guard
      activeMaterial?.descriptor.recoveryRecipientID
        == request.currentRecoveryRecipientID
    else {
      throw SecretSyncRecoveryError.invalidConfirmation
    }
    let admitted = try consume(
      evidence: request.blindConfirmation,
      requestID: request.requestID,
      descriptor: request.replacementRecoveryRecipient,
      expectedBranch: branch
    )
    let output = try operationEvidenceBuilder(
      .rotation,
      request.requestID,
      request.replacementRecoveryRecipient,
      admitted.commitment,
      nil
    )
    activeMaterial = admitted.material
    return output
  }

  private func makeRotationMaterial() throws -> (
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
