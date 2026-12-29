import Foundation

enum SecretSyncKeychainResult: Sendable, Equatable {
  case success(Data?)
  case notFound
  case duplicate
  case missingEntitlement
  case failure
}
