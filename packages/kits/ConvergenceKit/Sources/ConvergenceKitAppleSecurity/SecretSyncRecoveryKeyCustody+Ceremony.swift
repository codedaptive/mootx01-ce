import ConvergenceKit
import CryptoKit
import Foundation

extension SecretSyncRecoveryKeyCustody {
  func begin(
    requestID: UUID,
    descriptor: RecoveryRecipientDescriptor,
    branch: SecretSyncRecoveryBranch,
    phrase: String?,
    material: SecretSyncRecoveryDerivedMaterial?
  ) throws -> SecretSyncRecoveryConfirmationHandle {
    let handle = SecretSyncRecoveryConfirmationHandle(
      operation: branch.operation,
      sessionID: uuidSource(),
      challengeID: uuidSource(),
      tokenID: uuidSource(),
      requestID: requestID,
      recoveryRecipient: descriptor
    )
    let bytes = try Self.transcript(
      handle: handle,
      branch: branch,
      descriptor: descriptor
    )
    let pending = SecretSyncRecoveryPending(
      handle: handle,
      branch: branch,
      transcriptCommitment: Data(SHA256.hash(data: bytes)),
      phraseForReveal: phrase,
      material: material,
      state: .pending
    )
    pendingByToken[handle.tokenID] = pending
    return handle
  }

  struct Admitted: Sendable {
    let material: SecretSyncRecoveryDerivedMaterial
    let commitment: Data
  }

  func consume(
    evidence: BlindRecoveryConfirmationEvidence,
    requestID: UUID,
    descriptor: RecoveryRecipientDescriptor,
    expectedBranch: SecretSyncRecoveryBranch
  ) throws -> Admitted {
    let decoded = try Self.decodeEvidence(evidence.evidenceBytes)
    guard var pending = pendingByToken[decoded.tokenID] else {
      throw SecretSyncRecoveryError.missingCeremony
    }
    switch pending.state {
    case .cancelled:
      throw SecretSyncRecoveryError.cancelled
    case .consumed:
      throw SecretSyncRecoveryError.alreadyConsumed
    case .pending:
      throw SecretSyncRecoveryError.invalidConfirmation
    case .confirmed:
      break
    }
    // A break-glass token is admissible only for the exact intent its
    // confirmation committed to. The structural equality below would also
    // catch a mismatch; this check states the invariant where it is enforced.
    // The digests use the XOR-accumulate compare the commitment checks use,
    // not a short-circuiting one. An expected branch with no digest, an
    // unbound break-glass or a rotation or enrollment record replayed as one,
    // is refused here.
    if expectedBranch.operation == .breakGlass {
      guard
        let expected = expectedBranch.breakGlassIntentDigest,
        let confirmed = pending.branch.breakGlassIntentDigest,
        SecretSyncRecoveryFrame.constantTimeEqual32(expected, confirmed)
      else {
        throw SecretSyncRecoveryError.invalidConfirmation
      }
    }
    guard
      pending.branch == expectedBranch,
      pending.handle.operation == expectedBranch.operation,
      pending.handle.sessionID == decoded.sessionID,
      pending.handle.tokenID == decoded.tokenID,
      pending.handle.requestID == requestID,
      pending.handle.challengeID == evidence.challengeID,
      pending.handle.recoveryRecipient.recoveryRecipientID
        == evidence.recoveryRecipientID,
      pending.handle.recoveryRecipient == descriptor,
      let material = pending.material,
      material.descriptor == descriptor
    else {
      throw SecretSyncRecoveryError.invalidConfirmation
    }
    let transcript = try Self.transcript(
      handle: pending.handle,
      branch: expectedBranch,
      descriptor: descriptor
    )
    let commitment = Data(SHA256.hash(data: transcript))
    guard
      Self.constantTimeCommitment(commitment, decoded.commitment),
      Self.constantTimeCommitment(commitment, pending.transcriptCommitment)
    else {
      throw SecretSyncRecoveryError.invalidConfirmation
    }
    // Consumption is the linearization point. No output is built before this
    // irreversible state change, and output failure never restores the token.
    pending.state = .consumed
    pending.material = nil
    pending.phraseForReveal = nil
    pendingByToken[decoded.tokenID] = pending
    return Admitted(
      material: material,
      commitment: commitment
    )
  }
}
