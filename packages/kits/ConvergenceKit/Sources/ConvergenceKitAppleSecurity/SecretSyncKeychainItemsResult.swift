import Foundation

enum SecretSyncKeychainItemsResult: Sendable, Equatable {
  case success([Data])
  case notFound
  case missingEntitlement
  case failure
}
