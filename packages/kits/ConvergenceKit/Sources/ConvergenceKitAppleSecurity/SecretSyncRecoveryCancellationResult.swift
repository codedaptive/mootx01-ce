/// Truthful cancellation result for a process-local ceremony.
public enum SecretSyncRecoveryCancellationResult: Sendable, Hashable {
  case cancelled
  case tooLate
  case missing
}
