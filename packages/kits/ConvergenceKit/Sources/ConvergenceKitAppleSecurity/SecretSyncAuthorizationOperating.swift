protocol SecretSyncAuthorizationOperating: Sendable {
  func authorize(
    scope: SecretSyncAuthorizationScope
  ) async throws -> SecretSyncAuthorizedContext

  func invalidate(_ context: SecretSyncAuthorizedContext) async
}
