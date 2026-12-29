#if GLK_MIGRATION_V1_0_TO_V1_1
// CircuitBreakerState.swift

import CorpusKit
import CorpusKitProviders
import Foundation
import MootProductIdentity
import GeniusLocusKit
import LocusKit
import OSLog
import PersistenceKit
import SynapseKit

// MARK: - Circuit-breaker state

/// Tracks consecutive identical failures to detect deterministic failure loops
/// (e.g., a permanently oversized basis blob that causes step 7 to fail every
/// time moot-mgr respawns the migration). After `sharedContentCircuitBreakerThreshold`
/// identical failures, the migration is parked and the respawn loop idles.
/// Stored as an optional field in the migration record for backward compatibility:
/// old records decode with `circuitBreaker == nil`, meaning no failure history.
public struct CircuitBreakerState: Sendable, Codable, Equatable {
    /// Number of consecutive failures at `lastFailureState` with `lastFailureError`.
    public var failureCount: Int
    /// The committed migration state that was active when the last failure occurred.
    public var lastFailureState: SharedContentMigrationState?
    /// A brief, stable description of the last failure (for identity matching).
    public var lastFailureError: String?
    /// ISO8601 timestamp when the circuit breaker parked this migration.
    /// nil until the failure threshold is reached.
    public var parkedAt: String?
    /// The migration implementation version token active when the park was set.
    /// A version change causes the park to auto-clear on the next run, giving
    /// a new code build a fresh attempt without operator intervention.
    public var parkedUnderMigrationVersion: String?
}
#endif
