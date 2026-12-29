import ConvergenceKit
import Foundation

extension SecretSyncRecoveryKeyCustody {
  static func transcript(
    handle: SecretSyncRecoveryConfirmationHandle,
    branch: SecretSyncRecoveryBranch,
    descriptor: RecoveryRecipientDescriptor
  ) throws -> Data {
    guard handle.operation == branch.operation,
          handle.recoveryRecipient == descriptor
    else {
      throw SecretSyncRecoveryError.invalidConfirmation
    }
    var fields = [
      SecretSyncRecoveryFrameField(
        tag: 1,
        value: Data(
          "mootx01.secret-recovery.confirmation-transcript.v1".utf8
        )
      ),
      SecretSyncRecoveryFrameField(tag: 2, value: Data(branch.operation.rawValue.utf8)),
      SecretSyncRecoveryFrameField(tag: 3, value: SecretSyncRecoveryFrame.uuid(handle.sessionID)),
      SecretSyncRecoveryFrameField(tag: 4, value: SecretSyncRecoveryFrame.uuid(handle.tokenID)),
      SecretSyncRecoveryFrameField(tag: 5, value: SecretSyncRecoveryFrame.uuid(handle.requestID)),
      SecretSyncRecoveryFrameField(tag: 6, value: SecretSyncRecoveryFrame.uuid(handle.challengeID)),
      SecretSyncRecoveryFrameField(tag: 7, value: SecretSyncRecoveryFrame.uuid(descriptor.recoveryRecipientID)),
      SecretSyncRecoveryFrameField(tag: 8, value: try descriptorFrame(descriptor)),
    ]
    // Tags 1-8 above are common to every branch. Tag numbering below is
    // branch-local and deliberately not shared: tags 11 and 12 mean different
    // things in rotation than in break-glass, and tag 13 is the rotation
    // freshness frame but the break-glass intent digest. That is safe because
    // tag 2 carries the operation and the guard above pins
    // `handle.operation == branch.operation`, so two branches can never be
    // read against each other. Renumbering would change every transcript, and
    // so every confirmation commitment, that this function produces.
    switch branch {
    case .enrollment:
      break
    case let .rotation(
      scopeID,
      currentRecoveryRecipientID,
      currentGenerationID,
      replacementGenerationID,
      freshness
    ):
      fields += [
        .init(tag: 9, value: SecretSyncRecoveryFrame.uuid(scopeID.rawValue)),
        .init(tag: 10, value: SecretSyncRecoveryFrame.uuid(currentRecoveryRecipientID)),
        .init(tag: 11, value: SecretSyncRecoveryFrame.uuid(currentGenerationID.rawValue)),
        .init(tag: 12, value: SecretSyncRecoveryFrame.uuid(replacementGenerationID.rawValue)),
        .init(tag: 13, value: try freshnessFrame(freshness)),
      ]
    case let .breakGlass(
      scopeID,
      currentRecoveryRecipientID,
      sealedGenerationID,
      freshness,
      intentDigest
    ):
      fields += [
        .init(tag: 9, value: SecretSyncRecoveryFrame.uuid(scopeID.rawValue)),
        .init(tag: 10, value: SecretSyncRecoveryFrame.uuid(currentRecoveryRecipientID)),
        .init(tag: 11, value: SecretSyncRecoveryFrame.uuid(sealedGenerationID.rawValue)),
        .init(tag: 12, value: try freshnessFrame(freshness)),
      ]
      // Tag 13 is the SHA-256 of the canonical intent the recovery key will
      // sign. It is absent from the pre-confirmation transcript `begin`
      // commits to and present from `confirmBreakGlass` onward, so a bound
      // confirmation and an unbound one are different transcripts by
      // construction and neither can stand in for the other.
      if let intentDigest {
        fields.append(.init(tag: 13, value: intentDigest))
      }
    }
    return try SecretSyncRecoveryFrame.encode(fields)
  }

  static func descriptorFrame(
    _ descriptor: RecoveryRecipientDescriptor
  ) throws -> Data {
    try SecretSyncRecoveryFrame.encode([
      .init(tag: 1, value: SecretSyncRecoveryFrame.uuid(descriptor.recoveryRecipientID)),
      .init(tag: 2, value: Data(descriptor.keyAgreementPublicKey.algorithmIdentifier.utf8)),
      .init(tag: 3, value: descriptor.keyAgreementPublicKey.keyIdentifier),
      .init(tag: 4, value: descriptor.keyAgreementPublicKey.publicKeyBytes),
      .init(tag: 5, value: Data(descriptor.authorizationSigningPublicKey.algorithmIdentifier.utf8)),
      .init(tag: 6, value: descriptor.authorizationSigningPublicKey.keyIdentifier),
      .init(tag: 7, value: descriptor.authorizationSigningPublicKey.publicKeyBytes),
    ])
  }

  static func freshnessFrame(
    _ freshness: SecretBootstrapFreshnessCommitment
  ) throws -> Data {
    try SecretSyncRecoveryFrame.encode([
      .init(tag: 1, value: SecretSyncRecoveryFrame.uuid(freshness.scopeID.rawValue)),
      .init(tag: 2, value: SecretSyncRecoveryFrame.uint64(freshness.latestPolicyEpoch)),
      .init(tag: 3, value: freshness.headCommitDigest.bytes),
      .init(tag: 4, value: freshness.policyDigest.bytes),
    ])
  }
}
