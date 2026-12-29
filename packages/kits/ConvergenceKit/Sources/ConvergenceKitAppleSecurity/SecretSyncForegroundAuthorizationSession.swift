/// One explicitly owned foreground authorization session.
///
/// The session is deliberately type-distinct from authority authorization, so
/// a cached foreground context cannot be passed to a policy-authority method.
public actor SecretSyncForegroundAuthorizationSession {
  private let context: SecretSyncAuthorizedContext
  private let operations: any SecretSyncAuthorizationOperating
  private let foregroundState: any SecretSyncForegroundStateProviding
  private var isInvalidated = false

  init(
    context: SecretSyncAuthorizedContext,
    operations: any SecretSyncAuthorizationOperating,
    foregroundState: any SecretSyncForegroundStateProviding
  ) {
    self.context = context
    self.operations = operations
    self.foregroundState = foregroundState
  }

  func authorizedContext() async throws -> SecretSyncAuthorizedContext {
    guard !isInvalidated, context.scope == .foregroundHydration else {
      throw SecretSyncCustodyError.authorizationFailed
    }
    guard await foregroundState.isForegroundActive() else {
      // A retained LAContext is not proof that the app remains in the
      // foreground. Revoke it before any caller can reach a private handle.
      isInvalidated = true
      await operations.invalidate(context)
      throw SecretSyncCustodyError.backgroundOperationDenied
    }
    return context
  }

  /// Ends the foreground session and invalidates its authorization context.
  public func invalidate() async {
    guard !isInvalidated else { return }
    isInvalidated = true
    await operations.invalidate(context)
  }
}
