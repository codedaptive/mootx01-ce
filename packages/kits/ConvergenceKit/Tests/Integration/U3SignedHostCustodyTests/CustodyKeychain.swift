import Foundation
@_spi(SecretSyncPhysicalProof) @testable import ConvergenceKitAppleSecurity

actor CustodyKeychain: SecretSyncKeychainOperating {
  private var storage: [String: Data] = [:]
  private(set) var requests: [String] = []
  let denyReads: Bool
  init(denyReads: Bool = false) { self.denyReads = denyReads }
  func add(_ request: SecretSyncKeychainRequest) -> SecretSyncKeychainResult {
    requests.append("add")
    guard storage[request.storageKey] == nil, let data = request.data else { return .duplicate }
    storage[request.storageKey] = data
    return .success(nil)
  }
  func read(_ request: SecretSyncKeychainRequest) -> SecretSyncKeychainResult {
    requests.append("read")
    if denyReads { return .missingEntitlement }
    guard let data = storage[request.storageKey] else { return .notFound }
    return .success(data)
  }
  func readAll(_ request: SecretSyncKeychainRequest) -> SecretSyncKeychainItemsResult {
    requests.append("readAll")
    let matches = storage.filter { $0.key.hasPrefix(request.service + "\u{0}") }.map(\.value)
    return matches.isEmpty ? .notFound : .success(matches)
  }
  func delete(_ request: SecretSyncKeychainRequest) -> SecretSyncKeychainResult {
    requests.append("delete")
    guard storage.removeValue(forKey: request.storageKey) != nil else { return .notFound }
    return .success(nil)
  }
  func reset() { requests.removeAll() }
}
