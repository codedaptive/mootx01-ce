import Foundation

struct SecretSyncKeychainRequest: Sendable, Equatable {
  let service: String
  let account: String?
  let data: Data?
  let accessibility: SecretSyncKeychainAccessibility
  let synchronizable: Bool
  let usesDataProtectionKeychain: Bool

  // A nil group is intentional: omission selects the default application
  // access group without requiring a sharing entitlement.
  let accessGroup: String? = nil

  var storageKey: String { service + "\u{0}" + (account ?? "*") }
}
