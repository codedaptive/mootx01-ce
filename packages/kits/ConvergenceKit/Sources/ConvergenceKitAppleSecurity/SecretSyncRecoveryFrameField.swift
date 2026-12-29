import Foundation

struct SecretSyncRecoveryFrameField: Sendable, Hashable {
  let tag: UInt16
  let value: Data
}
