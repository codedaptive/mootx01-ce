enum SecretSyncRecoveryPendingState: Sendable {
  case pending
  case confirmed
  case consumed
  case cancelled
}
