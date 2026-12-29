#if GLK_MIGRATION_V1_0_TO_V1_1
// SharedContentMigrationError.swift

import CorpusKit
import CorpusKitProviders
import Foundation
import MootProductIdentity
import GeniusLocusKit
import LocusKit
import OSLog
import PersistenceKit
import SynapseKit

/// A migration failure that leaves the lane dark, carrying the exact state
/// and retry action.
public enum SharedContentMigrationError: Error, Equatable {
    /// One or more legacy source_ids do not resolve to an existing Drawer.
    /// The migration stops dark BEFORE any destructive step; drawers are
    /// never synthesized from chunk text.
    case orphanedLegacySources(ids: [String], state: SharedContentMigrationState)
    /// Post-rebuild verification found a mismatch; the deletion inventory
    /// and record are retained for diagnosis.
    case verificationFailed(reason: String)
    /// A storage step failed at the recorded state; re-run to resume.
    case storageFailure(state: SharedContentMigrationState, reason: String)
    /// Test-seam fault injection fired after the recorded state.
    case injectedFault(after: SharedContentMigrationState)
    /// Refused before legacy derived state is cleared because the declared
    /// training working-set budget cannot safely hold this estate.
    case insufficientTrainingCapacity(
        contentCount: Int, requiredBytes: UInt64, budgetBytes: UInt64)
    /// The circuit breaker parked this migration after repeated identical
    /// failures. Call `clearParkedSharedContentMigration` or wait for a
    /// version upgrade to allow retries. moot-mgr's respawn loop detects
    /// this case and idles instead of spinning at 100% CPU.
    case migrationParked(
        atState: SharedContentMigrationState,
        failureCount: Int,
        error: String,
        parkedAt: String)

    /// A brief, stable description used by the circuit breaker to detect
    /// consecutive identical failures. Volatile per-run context (timestamps,
    /// row IDs) is excluded; the error class and first 200 chars of the
    /// reason form a stable identity key.
    var briefDescription: String {
        switch self {
        case .orphanedLegacySources(_, let state):
            return "orphanedLegacySources:\(state.rawValue)"
        case .verificationFailed(let reason):
            return "verificationFailed:\(reason.prefix(200))"
        case .storageFailure(let state, let reason):
            return "storageFailure:\(state.rawValue):\(reason.prefix(200))"
        case .injectedFault(let after):
            return "injectedFault:\(after.rawValue)"
        case .insufficientTrainingCapacity:
            return "insufficientTrainingCapacity"
        case .migrationParked:
            return "migrationParked"
        }
    }
}
#endif
