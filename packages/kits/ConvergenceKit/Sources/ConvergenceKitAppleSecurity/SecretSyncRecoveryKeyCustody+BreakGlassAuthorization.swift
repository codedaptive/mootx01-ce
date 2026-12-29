import ConvergenceKit
import CryptoKit
import Foundation

extension SecretSyncRecoveryKeyCustody {
  /// Consumes one exact break-glass confirmation and signs only the canonical
  /// full-loss intent with the current recovery authorization key.
  ///
  /// The result is a leaf artifact. It creates no policy, commit, CloudKit or
  /// store graph, trusted device, purge record, or prepared transition.
  public func stageBreakGlassAuthorization(
    _ request: BreakGlassRecoveryRequest,
    intent: GlobalRecoveryTransitionIntent,
    freshnessAnchor: any ExternalBootstrapFreshnessAnchor
  ) async throws -> SecretSyncFullLossAuthorizationEvidence {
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
    let freshness = request.expectedFreshnessCommitment
    guard
      intent.challenge.requestID == request.requestID,
      intent.challenge.challengeID == pending.handle.challengeID,
      intent.challenge.sessionID == pending.handle.sessionID,
      intent.scopeID == request.scopeID,
      intent.currentGenerationID == request.sealedGenerationID,
      intent.currentRecoveryRecipient == descriptor,
      intent.currentRecoveryRecipient.recoveryRecipientID
        == request.recoveryRecipientID,
      intent.currentPolicyEpoch == freshness.latestPolicyEpoch,
      intent.currentCommitDigest == freshness.headCommitDigest,
      intent.currentPolicyDigest == freshness.policyDigest
    else {
      throw SecretSyncRecoveryError.invalidConfirmation
    }
    let canonicalIntent: Data
    do {
      canonicalIntent = try intent.canonicalBytes()
    } catch {
      throw SecretSyncRecoveryError.invalidConfirmation
    }
    // The digest of the exact bytes about to be signed. If it differs from the
    // one the confirmation committed to — that is, if any field of `intent`
    // was substituted after the user entered the phrase — `consume` refuses
    // before the token is spent, and nothing is signed.
    let branch = SecretSyncRecoveryBranch.breakGlass(
      scopeID: request.scopeID,
      currentRecoveryRecipientID: request.recoveryRecipientID,
      sealedGenerationID: request.sealedGenerationID,
      freshness: freshness,
      intentDigest: Data(SHA256.hash(data: canonicalIntent))
    )
    let admitted = try consume(
      evidence: request.blindConfirmation,
      requestID: request.requestID,
      descriptor: descriptor,
      expectedBranch: branch
    )
    // The process-local token is now irreversibly consumed. Any builder or
    // signing failure below cannot restore it or activate another operation.
    let custodyEvidence = try operationEvidenceBuilder(
      .breakGlass,
      request.requestID,
      descriptor,
      admitted.commitment,
      nil
    )
    let created: P256.Signing.ECDSASignature
    do {
      created = try admitted.material.authorizationSigningPrivateKey
        .signature(for: canonicalIntent)
    } catch {
      throw SecretSyncRecoveryError.outputFailure
    }
    let signature = Self.canonicalLowS(created.rawRepresentation)
    guard signature.count == 64 else {
      throw SecretSyncRecoveryError.outputFailure
    }
    return SecretSyncFullLossAuthorizationEvidence(
      custodyEvidence: custodyEvidence,
      intent: intent,
      signature: signature
    )
  }

  // Recovery authorization signatures use the same raw64 low-S rule as
  // `SecretSyncP256SignatureProvider`. CryptoKit performs ECDSA; this
  // representation-only transform replaces S with n-S when required.
  private static func canonicalLowS(_ raw: Data) -> Data {
    guard raw.count == 64 else { return Data() }
    let order = Data([
      0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00,
      0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
      0xbc, 0xe6, 0xfa, 0xad, 0xa7, 0x17, 0x9e, 0x84,
      0xf3, 0xb9, 0xca, 0xc2, 0xfc, 0x63, 0x25, 0x51,
    ])
    let halfOrder = Data([
      0x7f, 0xff, 0xff, 0xff, 0x80, 0x00, 0x00, 0x00,
      0x7f, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff,
      0xde, 0x73, 0x7d, 0x56, 0xd3, 0x8b, 0xcf, 0x42,
      0x79, 0xdc, 0xe5, 0x61, 0x7e, 0x31, 0x92, 0xa8,
    ])
    let s = Data(raw.suffix(32))
    guard !halfOrder.lexicographicallyPrecedes(s) else {
      var output = raw
      output.replaceSubrange(32..<64, with: subtract(order, s))
      return output
    }
    return raw
  }

  private static func subtract(_ lhs: Data, _ rhs: Data) -> Data {
    let left = [UInt8](lhs)
    let right = [UInt8](rhs)
    var output = [UInt8](repeating: 0, count: left.count)
    var borrow = 0
    for index in stride(from: left.count - 1, through: 0, by: -1) {
      var value = Int(left[index]) - Int(right[index]) - borrow
      if value < 0 {
        value += 256
        borrow = 1
      } else {
        borrow = 0
      }
      output[index] = UInt8(value)
    }
    return Data(output)
  }
}
