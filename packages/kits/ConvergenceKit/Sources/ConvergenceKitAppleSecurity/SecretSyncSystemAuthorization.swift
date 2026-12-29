import Foundation
import LocalAuthentication

actor SecretSyncSystemAuthorization: SecretSyncAuthorizationOperating {
  func authorize(
    scope: SecretSyncAuthorizationScope
  ) async throws -> SecretSyncAuthorizedContext {
    guard scope != .background else {
      throw SecretSyncCustodyError.backgroundOperationDenied
    }
    let context = LAContext()
    context.interactionNotAllowed = false
    // Authority calls may not consume a previous lock-screen biometric match.
    // Foreground-session reuse comes from retaining this one evaluated context,
    // never from a process-wide biometric reuse duration.
    context.touchIDAuthenticationAllowableReuseDuration = 0
    let reason: String
    switch scope {
    case .authority:
      reason = "Authorize a protected security operation"
    case .foregroundHydration:
      reason = "Unlock protected content for this session"
    case .background:
      throw SecretSyncCustodyError.backgroundOperationDenied
    }
    do {
      var availabilityError: NSError?
      guard
        context.canEvaluatePolicy(
          .deviceOwnerAuthentication,
          error: &availabilityError
        )
      else {
        throw SecretSyncCustodyError.authorizationFailed
      }
      _ = try await context.evaluatePolicy(
        .deviceOwnerAuthentication,
        localizedReason: reason
      )
      return SecretSyncAuthorizedContext(
        scope: scope,
        localAuthenticationContext: context
      )
    } catch let error as SecretSyncCustodyError {
      context.invalidate()
      throw error
    } catch {
      context.invalidate()
      throw SecretSyncCustodyError.authorizationFailed
    }
  }

  func invalidate(_ context: SecretSyncAuthorizedContext) {
    context.localAuthenticationContext?.invalidate()
  }
}
