import ConvergenceKit
import Foundation

extension SecretSyncRecoveryKeyCustody {
  static func confirmationEvidence(
    for pending: SecretSyncRecoveryPending
  ) throws -> BlindRecoveryConfirmationEvidence {
    let bytes = try SecretSyncRecoveryFrame.encode([
      .init(
        tag: 1,
        value: Data(
          "mootx01.secret-recovery.confirmation-evidence.v1".utf8
        )
      ),
      .init(tag: 2, value: SecretSyncRecoveryFrame.uuid(pending.handle.sessionID)),
      .init(tag: 3, value: SecretSyncRecoveryFrame.uuid(pending.handle.tokenID)),
      .init(tag: 4, value: pending.transcriptCommitment),
    ])
    return try BlindRecoveryConfirmationEvidence(
      recoveryRecipientID: pending.handle.recoveryRecipient
        .recoveryRecipientID,
      challengeID: pending.handle.challengeID,
      evidenceBytes: bytes
    )
  }

  static func decodeEvidence(_ bytes: Data) throws
    -> SecretSyncRecoveryDecodedEvidence
  {
    let fields = try SecretSyncRecoveryFrame.decode(bytes)
    guard
      fields.map(\.tag) == [1, 2, 3, 4],
      fields[0].value == Data(
        "mootx01.secret-recovery.confirmation-evidence.v1".utf8
      ),
      fields[3].value.count == 32
    else {
      throw SecretSyncRecoveryError.invalidConfirmation
    }
    return try SecretSyncRecoveryDecodedEvidence(
      sessionID: SecretSyncRecoveryFrame.uuid(from: fields[1].value),
      tokenID: SecretSyncRecoveryFrame.uuid(from: fields[2].value),
      commitment: fields[3].value
    )
  }

  static func defaultOperationEvidence(
    operation: SecretSyncRecoveryConfirmationOperation,
    requestID: UUID,
    descriptor: RecoveryRecipientDescriptor,
    commitment: Data,
    signature: Data?
  ) throws -> RecoveryOperationEvidence {
    var fields = [
      SecretSyncRecoveryFrameField(
        tag: 1,
        value: Data("mootx01.secret-recovery.operation-evidence.v1".utf8)
      ),
      .init(tag: 2, value: Data(operation.rawValue.utf8)),
      .init(tag: 3, value: SecretSyncRecoveryFrame.uuid(requestID)),
      .init(tag: 4, value: try descriptorFrame(descriptor)),
      .init(tag: 5, value: commitment),
    ]
    if let signature {
      fields.append(.init(tag: 6, value: signature))
    }
    return try RecoveryOperationEvidence(
      requestID: requestID,
      evidenceBytes: SecretSyncRecoveryFrame.encode(fields)
    )
  }

  static func constantTimeCommitment(_ lhs: Data, _ rhs: Data) -> Bool {
    SecretSyncRecoveryFrame.constantTimeEqual32(lhs, rhs)
  }
}
