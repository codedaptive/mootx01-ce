import Foundation
@_spi(SecretSyncPhysicalProof) @testable import ConvergenceKitAppleSecurity

actor CustodyAuthorization: SecretSyncAuthorizationOperating {
  func authorize(scope: SecretSyncAuthorizationScope) throws -> SecretSyncAuthorizedContext {
    SecretSyncAuthorizedContext.fixture(scope: scope, identifier: UUID())
  }
  func invalidate(_ context: SecretSyncAuthorizedContext) {}
}
