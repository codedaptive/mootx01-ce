actor SecretSyncLocalAuthorization {
  private let operations: any SecretSyncAuthorizationOperating
  private let foregroundState: any SecretSyncForegroundStateProviding

  init(
    operations: any SecretSyncAuthorizationOperating =
      SecretSyncSystemAuthorization(),
    foregroundState: any SecretSyncForegroundStateProviding =
      SecretSyncSystemForegroundState()
  ) {
    self.operations = operations
    self.foregroundState = foregroundState
  }

  func authorityContext() async throws -> SecretSyncAuthorizedContext {
    try await operations.authorize(scope: .authority)
  }

  func beginForegroundSession()
    async throws -> SecretSyncForegroundAuthorizationSession
  {
    guard await foregroundState.isForegroundActive() else {
      throw SecretSyncCustodyError.backgroundOperationDenied
    }
    let context = try await operations.authorize(
      scope: .foregroundHydration
    )
    guard await foregroundState.isForegroundActive() else {
      await operations.invalidate(context)
      throw SecretSyncCustodyError.backgroundOperationDenied
    }
    return SecretSyncForegroundAuthorizationSession(
      context: context,
      operations: operations,
      foregroundState: foregroundState
    )
  }

  func context(
    for scope: SecretSyncAuthorizationScope
  ) async throws -> SecretSyncAuthorizedContext {
    guard scope != .background else {
      // Deny before delegating, so background code cannot reach an operation
      // that could prompt or touch a private Keychain handle.
      throw SecretSyncCustodyError.backgroundOperationDenied
    }
    return try await operations.authorize(scope: scope)
  }

  func invalidate(_ context: SecretSyncAuthorizedContext) async {
    await operations.invalidate(context)
  }
}
