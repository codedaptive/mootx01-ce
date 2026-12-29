import ConvergenceKit
import CryptoKit
import Foundation

extension SecretSyncRecoveryKeyCustody {
  /// Confirms one complete 24-word phrase against the exact pending operation.
  ///
  /// Break-glass ceremonies are refused here. They authorize a signature over
  /// a specific `GlobalRecoveryTransitionIntent`, so they must commit to that
  /// intent as part of being confirmed; use
  /// `confirmBreakGlass(_:phrase:intent:)`. Admitting one through this method
  /// would produce a confirmation bound to no intent, which is exactly the
  /// substitution the ceremony exists to prevent.
  public func confirm(
    _ handle: SecretSyncRecoveryConfirmationHandle,
    phrase: String
  ) throws -> BlindRecoveryConfirmationEvidence {
    guard handle.operation != .breakGlass else {
      throw SecretSyncRecoveryError.invalidConfirmation
    }
    return try admit(handle, phrase: phrase, intentDigest: nil)
  }

  /// Confirms a break-glass phrase against the exact intent it authorizes.
  ///
  /// The canonical digest of `intent` is committed into the confirmation
  /// transcript before any evidence is returned, and `consume` admits only a
  /// transcript carrying that same digest. The signature the recovery key
  /// later produces therefore covers the intent the user confirmed and no
  /// other: substituting any field of `intent` between here and
  /// `stageBreakGlassAuthorization(_:intent:freshnessAnchor:)` changes the
  /// digest, and the confirmation is refused without being spent.
  ///
  /// `intent` has no default. An unbound break-glass confirmation is not
  /// representable, so no caller can omit the binding by accident.
  public func confirmBreakGlass(
    _ handle: SecretSyncRecoveryConfirmationHandle,
    phrase: String,
    intent: GlobalRecoveryTransitionIntent
  ) throws -> BlindRecoveryConfirmationEvidence {
    guard handle.operation == .breakGlass else {
      throw SecretSyncRecoveryError.invalidConfirmation
    }
    let canonicalIntent: Data
    do {
      canonicalIntent = try intent.canonicalBytes()
    } catch {
      throw SecretSyncRecoveryError.invalidConfirmation
    }
    return try admit(
      handle,
      phrase: phrase,
      intentDigest: Data(SHA256.hash(data: canonicalIntent))
    )
  }

  /// Shared confirmation path. `intentDigest` is non-nil exactly for
  /// break-glass, whose callers are the only ones that reach it.
  private func admit(
    _ handle: SecretSyncRecoveryConfirmationHandle,
    phrase: String,
    intentDigest: Data?
  ) throws -> BlindRecoveryConfirmationEvidence {
    guard var pending = pendingByToken[handle.tokenID] else {
      throw SecretSyncRecoveryError.missingCeremony
    }
    try requireExact(handle, pending: pending)
    switch pending.state {
    case .cancelled:
      throw SecretSyncRecoveryError.cancelled
    case .confirmed, .consumed:
      throw SecretSyncRecoveryError.alreadyConsumed
    case .pending:
      break
    }
    let mnemonic: SecretSyncRecoveryMnemonic
    let material: SecretSyncRecoveryDerivedMaterial
    do {
      mnemonic = try SecretSyncRecoveryMnemonic(phrase: phrase)
      material = try derivation.derive(
        masterSeed: mnemonic.masterSeed,
        recoveryRecipientID: pending.handle.recoveryRecipient
          .recoveryRecipientID
      )
    } catch {
      throw SecretSyncRecoveryError.invalidConfirmation
    }
    guard material.descriptor == pending.handle.recoveryRecipient else {
      throw SecretSyncRecoveryError.invalidConfirmation
    }
    // The phrase is admitted against the branch exactly as `begin` recorded
    // it, proving the ceremony was not altered between begin and confirmation.
    let transcript = try Self.transcript(
      handle: pending.handle,
      branch: pending.branch,
      descriptor: material.descriptor
    )
    guard Self.constantTimeCommitment(
      Data(SHA256.hash(data: transcript)),
      pending.transcriptCommitment
    ) else {
      throw SecretSyncRecoveryError.invalidConfirmation
    }
    if let intentDigest {
      // Break-glass binds here. The branch acquires the intent digest and the
      // stored commitment is replaced by the transcript that carries it, so
      // the intent-free transcript is no longer admissible for this token.
      guard let bound = pending.branch.boundToBreakGlassIntent(intentDigest)
      else {
        throw SecretSyncRecoveryError.invalidConfirmation
      }
      let boundTranscript = try Self.transcript(
        handle: pending.handle,
        branch: bound,
        descriptor: material.descriptor
      )
      pending.branch = bound
      pending.transcriptCommitment = Data(SHA256.hash(data: boundTranscript))
    }
    pending.state = .confirmed
    pending.material = material
    pending.phraseForReveal = nil
    pendingByToken[handle.tokenID] = pending
    return try Self.confirmationEvidence(for: pending)
  }

  func requireExact(
    _ handle: SecretSyncRecoveryConfirmationHandle,
    pending: SecretSyncRecoveryPending
  ) throws {
    guard pending.handle == handle else {
      throw SecretSyncRecoveryError.invalidConfirmation
    }
  }
}
