protocol SecretSyncForegroundStateProviding: Sendable {
  func isForegroundActive() async -> Bool
}
