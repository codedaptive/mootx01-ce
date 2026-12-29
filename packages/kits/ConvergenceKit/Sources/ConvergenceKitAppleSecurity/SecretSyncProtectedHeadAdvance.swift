import ConvergenceKit
import Foundation

/// One proposed local-head advance with an explicit predecessor binding.
public struct SecretSyncProtectedHeadAdvance: Sendable, Hashable {
  public let expectedHead: SecretBootstrapFreshnessCommitment
  public let predecessorHeadDigest: SecretRecordDigest
  public let candidate: SecretBootstrapFreshnessCommitment

  public init(
    expectedHead: SecretBootstrapFreshnessCommitment,
    predecessorHeadDigest: SecretRecordDigest,
    candidate: SecretBootstrapFreshnessCommitment
  ) {
    self.expectedHead = expectedHead
    self.predecessorHeadDigest = predecessorHeadDigest
    self.candidate = candidate
  }
}
