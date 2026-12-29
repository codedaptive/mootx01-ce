/// Fixed, payload-free failures emitted by Apple SecretSync custody.
public enum SecretSyncCustodyError: Error, Sendable, Equatable {
  case missingHandle
  case corruptHandle
  case duplicateHandle
  case authorizationFailed
  case hardwareUnavailable
  case cryptographicFailure
  case invalidProof
  case backgroundOperationDenied
  case missingProtectedHead
  case corruptProtectedHead
  case rollbackDetected
  case missingEntitlement
}
