@testable import ConvergenceKitAppleSecurity

/// Builds the opt-in hardware harness with an injected active state because a
/// SwiftPM CLI test process has no application lifecycle. This exercises real
/// Secure Enclave and Keychain custody, but it does not claim to verify the
/// production UIApplication/NSApplication foreground-state integration.
/// R-327's test-service seam confines both role records to
/// `<serviceOverride>.<role>`; only the explicit Keychain opt-in uses this harness.
func makeSecretSyncHardwareCustodyForCLITest(
  serviceOverride: String
) -> SecretSyncSecureEnclaveCustody {
  SecretSyncSecureEnclaveCustody(
    handleStore: SecretSyncKeychainHandleStore(serviceOverride: serviceOverride),
    authorization: SecretSyncLocalAuthorization(
      foregroundState: SecretSyncTestOnlyActiveForegroundState()
    )
  )
}

private struct SecretSyncTestOnlyActiveForegroundState:
  SecretSyncForegroundStateProviding
{
  func isForegroundActive() async -> Bool { true }
}
