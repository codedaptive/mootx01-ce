import ConvergenceKit
import Foundation

@testable import ConvergenceKitAppleSecurity

actor StaleWriteCoordinatingKeychain: SecretSyncKeychainOperating {
  private let lowerEpoch: UInt64
  private var storage: [String: Data] = [:]
  private var lowerAddIsHeld = false
  private var heldLowerAdd: CheckedContinuation<Void, Never>?
  private var lowerHeldWaiters: [CheckedContinuation<Void, Never>] = []

  init(lowerEpoch: UInt64) {
    self.lowerEpoch = lowerEpoch
  }

  func add(_ request: SecretSyncKeychainRequest) async -> SecretSyncKeychainResult {
    guard request.account != nil, let data = request.data else {
      return .failure
    }
    let commitment = try? PropertyListDecoder().decode(
      SecretBootstrapFreshnessCommitment.self,
      from: data
    )
    if commitment?.latestPolicyEpoch == lowerEpoch {
      lowerAddIsHeld = true
      let waiters = lowerHeldWaiters
      lowerHeldWaiters.removeAll()
      for waiter in waiters {
        waiter.resume()
      }
      await withCheckedContinuation { continuation in
        heldLowerAdd = continuation
      }
    }
    guard storage[request.storageKey] == nil else { return .duplicate }
    storage[request.storageKey] = data
    if commitment?.latestPolicyEpoch != lowerEpoch {
      heldLowerAdd?.resume()
      heldLowerAdd = nil
    }
    return .success(nil)
  }

  func read(_ request: SecretSyncKeychainRequest) -> SecretSyncKeychainResult {
    guard let data = storage[request.storageKey] else { return .notFound }
    return .success(data)
  }

  func readAll(
    _ request: SecretSyncKeychainRequest
  ) -> SecretSyncKeychainItemsResult {
    let prefix = request.service + "\u{0}"
    let matches =
      storage
      .filter { $0.key.hasPrefix(prefix) }
      .map(\.value)
    return matches.isEmpty ? .notFound : .success(matches)
  }

  func delete(_ request: SecretSyncKeychainRequest) -> SecretSyncKeychainResult {
    guard storage.removeValue(forKey: request.storageKey) != nil else {
      return .notFound
    }
    return .success(nil)
  }

  func waitUntilLowerAddIsHeld() async {
    guard !lowerAddIsHeld else { return }
    await withCheckedContinuation { continuation in
      lowerHeldWaiters.append(continuation)
    }
  }
}
