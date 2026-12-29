import ConvergenceKit
import Foundation

@testable import ConvergenceKitAppleSecurity

actor MissingEntitlementKeychain: SecretSyncKeychainOperating {
  func add(_ request: SecretSyncKeychainRequest) -> SecretSyncKeychainResult {
    .missingEntitlement
  }

  func read(_ request: SecretSyncKeychainRequest) -> SecretSyncKeychainResult {
    .missingEntitlement
  }

  func readAll(
    _ request: SecretSyncKeychainRequest
  ) -> SecretSyncKeychainItemsResult {
    .missingEntitlement
  }

  func delete(_ request: SecretSyncKeychainRequest) -> SecretSyncKeychainResult {
    .missingEntitlement
  }
}

actor RecordingKeychain: SecretSyncKeychainOperating {
  private(set) var requests: [SecretSyncKeychainRequest] = []
  private(set) var writeCount = 0
  private var storage: [String: Data] = [:]
  private var readResults: [SecretSyncKeychainResult]

  init(readResults: [SecretSyncKeychainResult] = []) {
    self.readResults = readResults
  }

  func add(_ request: SecretSyncKeychainRequest) -> SecretSyncKeychainResult {
    requests.append(request)
    writeCount += 1
    guard storage[request.storageKey] == nil, let data = request.data else {
      return .duplicate
    }
    storage[request.storageKey] = data
    return .success(nil)
  }

  func read(_ request: SecretSyncKeychainRequest) -> SecretSyncKeychainResult {
    requests.append(request)
    if !readResults.isEmpty {
      return readResults.removeFirst()
    }
    guard let data = storage[request.storageKey] else { return .notFound }
    return .success(data)
  }

  func readAll(
    _ request: SecretSyncKeychainRequest
  ) -> SecretSyncKeychainItemsResult {
    requests.append(request)
    let prefix = request.service + "\u{0}"
    let matches =
      storage
      .filter { $0.key.hasPrefix(prefix) }
      .map(\.value)
    return matches.isEmpty ? .notFound : .success(matches)
  }

  func delete(_ request: SecretSyncKeychainRequest) -> SecretSyncKeychainResult {
    requests.append(request)
    writeCount += 1
    guard storage.removeValue(forKey: request.storageKey) != nil else {
      return .notFound
    }
    return .success(nil)
  }

  func seed(service: String, account: String, data: Data) {
    storage[service + "\u{0}" + account] = data
  }

  func resetRequests() {
    requests.removeAll()
  }
}
