import ConvergenceKit
import Foundation

@testable import ConvergenceKitAppleSecurity

actor RecordingAuthorizationOperations:
  SecretSyncAuthorizationOperating
{
  private(set) var authorityRequestCount = 0
  private(set) var foregroundRequestCount = 0
  private(set) var invalidationCount = 0
  var requestCount: Int { authorityRequestCount + foregroundRequestCount }

  func authorize(
    scope: SecretSyncAuthorizationScope
  ) throws -> SecretSyncAuthorizedContext {
    switch scope {
    case .authority:
      authorityRequestCount += 1
    case .foregroundHydration:
      foregroundRequestCount += 1
    case .background:
      throw SecretSyncCustodyError.backgroundOperationDenied
    }
    return SecretSyncAuthorizedContext.fixture(
      scope: scope,
      identifier: UUID()
    )
  }

  func invalidate(_ context: SecretSyncAuthorizedContext) {
    invalidationCount += 1
  }
}

actor MutableForegroundState: SecretSyncForegroundStateProviding {
  private var isActive: Bool

  init(isActive: Bool) {
    self.isActive = isActive
  }

  func isForegroundActive() -> Bool { isActive }

  func setActive(_ isActive: Bool) {
    self.isActive = isActive
  }
}
