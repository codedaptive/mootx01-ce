import ConvergenceKit
import Foundation

extension SecretSyncRecoveryKeyCustody {
  /// Begins explicit full-loss staging against the current public descriptor.
  ///
  /// The current phrase is not retained or revealed by this operation. The
  /// complete phrase and the exact intent this recovery authorizes must both
  /// be supplied later to `confirmBreakGlass(_:phrase:intent:)`.
  ///
  /// The intent cannot be supplied here: it embeds the challenge and session
  /// identifiers minted inside this call, so the caller first learns them from
  /// the returned handle.
  public func beginBreakGlass(
    requestID: UUID,
    scopeID: SecretScopeID,
    currentRecoveryRecipient: RecoveryRecipientDescriptor,
    sealedGenerationID: SecretGenerationID,
    expectedFreshnessCommitment: SecretBootstrapFreshnessCommitment
  ) throws -> SecretSyncRecoveryConfirmationHandle {
    guard
      scopeID == expectedFreshnessCommitment.scopeID
    else {
      throw SecretSyncRecoveryError.invalidConfirmation
    }
    return try begin(
      requestID: requestID,
      descriptor: currentRecoveryRecipient,
      branch: .breakGlass(
        scopeID: scopeID,
        currentRecoveryRecipientID:
          currentRecoveryRecipient.recoveryRecipientID,
        sealedGenerationID: sealedGenerationID,
        freshness: expectedFreshnessCommitment,
        intentDigest: nil
      ),
      phrase: nil,
      material: nil
    )
  }

  /// Stages unsigned break-glass custody evidence. Recovery authority requires
  /// `stageBreakGlassAuthorization(_:intent:freshnessAnchor:)`, which signs the
  /// intent.
  public func stageBreakGlass(
    _ request: BreakGlassRecoveryRequest,
    freshnessAnchor: any ExternalBootstrapFreshnessAnchor
  ) async throws -> RecoveryOperationEvidence {
    let latest = try await freshnessAnchor.latestCommitment(
      for: request.scopeID
    )
    guard latest == request.expectedFreshnessCommitment else {
      throw SecretSyncRecoveryError.freshnessMismatch
    }
    guard let pending = pendingFor(request.blindConfirmation) else {
      throw SecretSyncRecoveryError.missingCeremony
    }
    let descriptor = pending.handle.recoveryRecipient
    // This path signs nothing. It reuses the intent digest the confirmation
    // committed to, read from live custody state and never from the caller.
    // `consume` therefore admits the token once, on either stage path. An
    // unbound break-glass confirmation cannot reach `.confirmed`, because
    // `confirmBreakGlass(_:phrase:intent:)` always binds.
    let branch = SecretSyncRecoveryBranch.breakGlass(
      scopeID: request.scopeID,
      currentRecoveryRecipientID: request.recoveryRecipientID,
      sealedGenerationID: request.sealedGenerationID,
      freshness: request.expectedFreshnessCommitment,
      intentDigest: pending.branch.breakGlassIntentDigest
    )
    let admitted = try consume(
      evidence: request.blindConfirmation,
      requestID: request.requestID,
      descriptor: descriptor,
      expectedBranch: branch
    )
    return try operationEvidenceBuilder(
      .breakGlass,
      request.requestID,
      descriptor,
      admitted.commitment,
      nil
    )
  }

  func pendingFor(
    _ evidence: BlindRecoveryConfirmationEvidence
  ) -> SecretSyncRecoveryPending? {
    guard
      let decoded = try? Self.decodeEvidence(evidence.evidenceBytes)
    else {
      return nil
    }
    return pendingByToken[decoded.tokenID]
  }
}
