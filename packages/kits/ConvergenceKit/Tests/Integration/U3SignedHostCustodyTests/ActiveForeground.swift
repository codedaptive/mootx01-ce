@_spi(SecretSyncPhysicalProof) @testable import ConvergenceKitAppleSecurity

actor ActiveForeground: SecretSyncForegroundStateProviding {
  func isForegroundActive() -> Bool { true }
}
