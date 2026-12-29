protocol SecretSyncKeychainOperating: Sendable {
  func add(
    _ request: SecretSyncKeychainRequest
  ) async -> SecretSyncKeychainResult

  func read(
    _ request: SecretSyncKeychainRequest
  ) async -> SecretSyncKeychainResult

  func readAll(
    _ request: SecretSyncKeychainRequest
  ) async -> SecretSyncKeychainItemsResult

  func delete(
    _ request: SecretSyncKeychainRequest
  ) async -> SecretSyncKeychainResult
}
