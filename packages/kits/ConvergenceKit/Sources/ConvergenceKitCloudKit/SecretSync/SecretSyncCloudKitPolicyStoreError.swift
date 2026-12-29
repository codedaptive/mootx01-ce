// The fixed failures SecretSyncCloudKitPolicyStore throws.

import CloudKit
import ConvergenceKit
import Foundation

/// Fixed, payload-free failures from exact CloudKit policy reconstruction.
public enum SecretSyncCloudKitPolicyStoreError: Error, Sendable, Equatable {
    case incompleteFetchResults
    case incompleteRecordSet
    case invalidCanonicalRecord
    case referenceMismatch
    case competingStagedPolicies
    case immutableWriteFailed
    case headRollbackDetected
    case conditionalWriteConflict
    case transportFailure
}
