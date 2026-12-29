import Foundation

/// Explicit outcome from a compare-and-advance attempt.
public enum SecretPolicyAdvanceResult: Sendable, Hashable {
    case advanced(SecretPolicyStoreHead)
    case forkDetected(
        currentHead: SecretPolicyStoreHead,
        competingCommitDigest: SecretRecordDigest
    )
}
