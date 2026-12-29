@testable import ConvergenceKitAppleSecurity

/// The generation custody handed to the hardware proof's checkpoint closure,
/// or nil while the closure has not run.
actor HardwareCheckpointRecorder {
  private(set) var generation: SecretSyncCustodyCredentialGeneration?

  func record(_ generation: SecretSyncCustodyCredentialGeneration) {
    self.generation = generation
  }
}
