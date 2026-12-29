import ConvergenceKit
import Foundation
import Security
import Testing

@testable import ConvergenceKitAppleSecurity

/// Reads both role attributes through the R-327 `<serviceOverride>.<role>` test-service seam.
func hardwareAttributesAreLocked(
  _ generation: SecretSyncCustodyCredentialGeneration,
  serviceOverride: String
) throws -> Bool {
  for role in [SecretSyncStoredKeyRole.signing, .agreement] {
    var query: [String: Any] = [
      kSecClass as String: kSecClassGenericPassword,
      kSecAttrService as String: serviceOverride + "." + role.rawValue,
      kSecAttrAccount as String:
        generation.credentialID.rawValue.uuidString.lowercased(),
      kSecAttrSynchronizable as String: kCFBooleanFalse!,
      kSecReturnAttributes as String: kCFBooleanTrue!,
      kSecMatchLimit as String: kSecMatchLimitOne,
    ]
    #if os(macOS)
      query[kSecUseDataProtectionKeychain as String] = kCFBooleanTrue
    #endif
    var returned: CFTypeRef?
    guard
      SecItemCopyMatching(query as CFDictionary, &returned) == errSecSuccess,
      let attributes = returned as? [String: Any],
      attributes[kSecAttrAccessible as String] as? String
        == kSecAttrAccessibleWhenUnlockedThisDeviceOnly as String,
      (attributes[kSecAttrSynchronizable as String] as? Bool) != true
    else {
      return false
    }
  }
  return true
}

/// Proves both exact role records are absent under the R-327 test-service seam.
func hardwareCredentialIsAbsent(
  _ generation: SecretSyncCustodyCredentialGeneration,
  serviceOverride: String
) throws -> Bool {
  var statuses: [OSStatus] = []
  for role in [SecretSyncStoredKeyRole.signing, .agreement] {
    var query: [String: Any] = [
      kSecClass as String: kSecClassGenericPassword,
      kSecAttrService as String: serviceOverride + "." + role.rawValue,
      kSecAttrAccount as String:
        generation.credentialID.rawValue.uuidString.lowercased(),
      kSecAttrSynchronizable as String: kCFBooleanFalse!,
      kSecMatchLimit as String: kSecMatchLimitOne,
    ]
    #if os(macOS)
      query[kSecUseDataProtectionKeychain as String] = kCFBooleanTrue
    #endif
    statuses.append(SecItemCopyMatching(query as CFDictionary, nil))
  }
  for status in statuses {
    #expect(status == errSecItemNotFound)
  }
  guard statuses.allSatisfy({ $0 == errSecItemNotFound }) else {
    throw SecretSyncCustodyError.cryptographicFailure
  }
  return true
}
