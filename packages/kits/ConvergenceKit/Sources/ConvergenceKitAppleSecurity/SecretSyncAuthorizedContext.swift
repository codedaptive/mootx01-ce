import Foundation
import LocalAuthentication

final class SecretSyncAuthorizedContext: @unchecked Sendable {
  let scope: SecretSyncAuthorizationScope
  let identifier: UUID
  let localAuthenticationContext: LAContext?

  init(
    scope: SecretSyncAuthorizationScope,
    identifier: UUID = UUID(),
    localAuthenticationContext: LAContext
  ) {
    self.scope = scope
    self.identifier = identifier
    self.localAuthenticationContext = localAuthenticationContext
  }

  static func fixture(
    scope: SecretSyncAuthorizationScope,
    identifier: UUID
  ) -> SecretSyncAuthorizedContext {
    SecretSyncAuthorizedContext(
      scope: scope,
      identifier: identifier,
      localAuthenticationContext: LAContext()
    )
  }
}
