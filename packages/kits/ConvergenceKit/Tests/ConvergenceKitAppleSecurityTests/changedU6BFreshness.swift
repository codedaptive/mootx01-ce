import ConvergenceKit

@testable import ConvergenceKitAppleSecurity

func changedU6BFreshness(
  _ original: SecretBootstrapFreshnessCommitment,
  epoch: UInt64? = nil,
  head: SecretRecordDigest? = nil,
  policy: SecretRecordDigest? = nil
) throws -> SecretBootstrapFreshnessCommitment {
  try SecretBootstrapFreshnessCommitment(
    scopeID: original.scopeID,
    latestPolicyEpoch: epoch ?? original.latestPolicyEpoch,
    headCommitDigest: head ?? original.headCommitDigest,
    policyDigest: policy ?? original.policyDigest
  )
}
