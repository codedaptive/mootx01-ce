import Foundation

struct SecretSyncRecoveryDecodedEvidence: Sendable {
  let sessionID: UUID
  let tokenID: UUID
  let commitment: Data
}
