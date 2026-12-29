import ConvergenceKit
import Foundation

struct SecretSyncStoredKeyRecord: Sendable, Codable, Equatable {
  let credentialID: DeviceCredentialID
  let handleID: UUID
  let role: SecretSyncStoredKeyRole
  let opaqueKeyRepresentation: Data
  let publicKeyBytes: Data
}
