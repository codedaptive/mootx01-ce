import Foundation
import Security

actor SecretSyncSystemKeychain: SecretSyncKeychainOperating {
  func add(
    _ request: SecretSyncKeychainRequest
  ) -> SecretSyncKeychainResult {
    guard let data = request.data else { return .failure }
    var attributes = baseAttributes(request)
    attributes[kSecValueData as String] = data
    attributes[kSecAttrAccessible as String] =
      kSecAttrAccessibleWhenUnlockedThisDeviceOnly
    return Self.classifiedResult(
      for: SecItemAdd(attributes as CFDictionary, nil)
    )
  }

  func read(
    _ request: SecretSyncKeychainRequest
  ) -> SecretSyncKeychainResult {
    var query = baseAttributes(request)
    query[kSecReturnData as String] = kCFBooleanTrue
    query[kSecMatchLimit as String] = kSecMatchLimitOne
    var returned: CFTypeRef?
    let status = SecItemCopyMatching(query as CFDictionary, &returned)
    guard status == errSecSuccess else {
      return Self.classifiedResult(for: status)
    }
    guard let data = returned as? Data else { return .failure }
    return .success(data)
  }

  func readAll(
    _ request: SecretSyncKeychainRequest
  ) -> SecretSyncKeychainItemsResult {
    var query = baseAttributes(request)
    query[kSecReturnData as String] = kCFBooleanTrue
    query[kSecMatchLimit as String] = kSecMatchLimitAll
    var returned: CFTypeRef?
    let status = SecItemCopyMatching(query as CFDictionary, &returned)
    switch status {
    case errSecSuccess:
      if let values = returned as? [Data], !values.isEmpty {
        return .success(values)
      }
      if let value = returned as? Data {
        return .success([value])
      }
      return .failure
    case errSecItemNotFound:
      return .notFound
    case errSecMissingEntitlement:
      return .missingEntitlement
    default:
      return .failure
    }
  }

  func delete(
    _ request: SecretSyncKeychainRequest
  ) -> SecretSyncKeychainResult {
    Self.classifiedResult(
      for: SecItemDelete(baseAttributes(request) as CFDictionary)
    )
  }

  private func baseAttributes(
    _ request: SecretSyncKeychainRequest
  ) -> [String: Any] {
    var attributes: [String: Any] = [
      kSecClass as String: kSecClassGenericPassword,
      kSecAttrService as String: request.service,
      kSecAttrSynchronizable as String:
        request.synchronizable ? kCFBooleanTrue! : kCFBooleanFalse!,
    ]
    if let account = request.account {
      attributes[kSecAttrAccount as String] = account
    }
    #if os(macOS)
      if request.usesDataProtectionKeychain {
        attributes[kSecUseDataProtectionKeychain as String] = kCFBooleanTrue
      }
    #endif
    return attributes
  }

  nonisolated static func classifiedResult(
    for status: OSStatus
  ) -> SecretSyncKeychainResult {
    switch status {
    case errSecSuccess:
      .success(nil)
    case errSecItemNotFound:
      .notFound
    case errSecDuplicateItem:
      .duplicate
    case errSecMissingEntitlement:
      .missingEntitlement
    default:
      .failure
    }
  }
}
