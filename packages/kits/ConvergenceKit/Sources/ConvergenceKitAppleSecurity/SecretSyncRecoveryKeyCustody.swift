import ConvergenceKit
import Foundation

/// Process-local deterministic recovery custody and one-shot confirmation gate.
///
/// This actor deliberately performs no Keychain, Secure Enclave,
/// LocalAuthentication, Passwords, CloudKit, or persistence operation.
public actor SecretSyncRecoveryKeyCustody:
  SecretSyncRecoveryRecipientCustody
{
  typealias EvidenceBuilder = @Sendable (
    SecretSyncRecoveryConfirmationOperation,
    UUID,
    RecoveryRecipientDescriptor,
    Data,
    Data?
  ) throws -> RecoveryOperationEvidence

  let entropySource: @Sendable () throws -> Data
  let uuidSource: @Sendable () -> UUID
  let operationEvidenceBuilder: EvidenceBuilder
  let derivation: SecretSyncRecoverySeedDerivation
  var pendingByToken: [UUID: SecretSyncRecoveryPending] = [:]
  var activeMaterial: SecretSyncRecoveryDerivedMaterial?

  /// Creates prompt-free process-local custody using system cryptographic
  /// randomness.
  public init() {
    entropySource = Self.randomEntropy
    uuidSource = UUID.init
    operationEvidenceBuilder = Self.defaultOperationEvidence
    derivation = SecretSyncRecoverySeedDerivation()
  }

  init(
    entropySource: @escaping @Sendable () throws -> Data,
    uuidSource: @escaping @Sendable () -> UUID,
    operationEvidenceBuilder: @escaping EvidenceBuilder,
    derivation: SecretSyncRecoverySeedDerivation = .init()
  ) {
    self.entropySource = entropySource
    self.uuidSource = uuidSource
    self.operationEvidenceBuilder = operationEvidenceBuilder
    self.derivation = derivation
  }

  /// Returns the currently activated public recovery descriptor, if any.
  public func globalRecoveryRecipient() async throws
    -> RecoveryRecipientDescriptor?
  {
    activeMaterial?.descriptor
  }

  /// Reveals a generated phrase exactly once for enrollment or rotation.
  public func revealPhrase(
    for handle: SecretSyncRecoveryConfirmationHandle
  ) throws -> String {
    guard var pending = pendingByToken[handle.tokenID] else {
      throw SecretSyncRecoveryError.missingCeremony
    }
    try requireExact(handle, pending: pending)
    switch pending.state {
    case .cancelled:
      throw SecretSyncRecoveryError.cancelled
    case .consumed, .confirmed:
      throw SecretSyncRecoveryError.alreadyConsumed
    case .pending:
      break
    }
    guard let phrase = pending.phraseForReveal else {
      throw SecretSyncRecoveryError.alreadyConsumed
    }
    pending.phraseForReveal = nil
    pendingByToken[handle.tokenID] = pending
    return phrase
  }

  /// Cancels a pending or confirmed ceremony without creating authority.
  public func cancel(
    _ handle: SecretSyncRecoveryConfirmationHandle
  ) -> SecretSyncRecoveryCancellationResult {
    guard var pending = pendingByToken[handle.tokenID],
          pending.handle == handle
    else {
      return .missing
    }
    switch pending.state {
    case .pending, .confirmed:
      pending.state = .cancelled
      pending.material = nil
      pending.phraseForReveal = nil
      pendingByToken[handle.tokenID] = pending
      return .cancelled
    case .consumed:
      return .tooLate
    case .cancelled:
      return .cancelled
    }
  }

  private static func randomEntropy() throws -> Data {
    var generator = SystemRandomNumberGenerator()
    return Data((0..<32).map { _ in UInt8.random(in: .min ... .max, using: &generator) })
  }
}
