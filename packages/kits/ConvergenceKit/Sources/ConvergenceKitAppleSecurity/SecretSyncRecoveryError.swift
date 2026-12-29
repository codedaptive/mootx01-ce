/// Fixed, payload-free recovery failures.
public enum SecretSyncRecoveryError: Error, Sendable, Equatable {
  case invalidMnemonic
  case invalidMasterSeed
  case derivationExhausted
  case roleCollision
  case invalidPublicKey
  case invalidConfirmation
  case missingCeremony
  case alreadyConsumed
  case cancelled
  case freshnessMismatch
  case outputFailure
}
