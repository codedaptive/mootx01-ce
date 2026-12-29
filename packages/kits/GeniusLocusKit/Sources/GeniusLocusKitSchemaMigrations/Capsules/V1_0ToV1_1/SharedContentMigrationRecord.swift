#if GLK_MIGRATION_V1_0_TO_V1_1
// SharedContentMigrationRecord.swift

import CorpusKit
import CorpusKitProviders
import Foundation
import MootProductIdentity
import GeniusLocusKit
import LocusKit
import OSLog
import PersistenceKit
import SynapseKit

// MARK: - Durable record

/// The persisted migration record (one singleton row per estate).
public struct SharedContentMigrationRecord: Sendable, Codable, Equatable {
    public var state: SharedContentMigrationState
    /// The layout marks detection observed ("legacy-chunks+metadata",
    /// "legacy-chunks", "fresh").
    public var detectedLayout: String
    /// Exact legacy chunk IDs (the BM25/vector deletion inventory).
    public var legacyChunkIDs: [String]
    /// Exact legacy vector keys (itemID|vectorIndex|modelID triples).
    public var legacyVectorKeys: [String]
    /// Protected-state baseline folds (table → contentFold) captured
    /// BEFORE any destructive step.
    public var protectedBaseline: [String: String]
    /// Rebuild resume cursor: the last id of the last committed batch of the
    /// `drawerIndexRebuilt` walk, in the intake's training order
    /// (`activeContentIDs()`: filedAt, content bytes, id with ASCII case
    /// folded, then id bytes). A hint for where a resumed walk continues,
    /// never proof of coverage: a resumed run reconciles the ids before it.
    public var rebuildCursor: String?
    /// Drawers the rebuild has covered: a running figure while the step
    /// walks, the active list's size once the step completes.
    public var rebuiltContentCount: Int
    /// Estimated reclaimable bytes recorded at reclaimPending.
    public var estimatedReclaimableBytes: Int64?
    /// Filesystem bytes actually released by the maintenance pass at
    /// completion (nil until `completeSharedContentReclaim` runs).
    public var reclaimedBytes: Int64?
    /// Inventory counts persisted at completion so the bulky ID lists can be
    /// trimmed from the record. A list of 1.1M keys is about 60 MB; the
    /// evidence is consumed at verification.
    public var legacyChunkCount: Int?
    public var legacyVectorKeyCount: Int?
    /// The ensemble/configuration fingerprint the migration completed
    /// under. Wiring a DIFFERENT configuration over a
    /// completed record is a follow-on upgrade, never trusted as complete.
    public var ensembleFingerprint: String?
    /// Per-provider basis generations (modelID → basis digest) recorded at
    /// `basesTrained` and re-verified at `verified`.
    public var providerGenerations: [String: String]?
    /// Circuit-breaker failure tracking. nil when the record carries none.
    /// Swift's synthesized Codable uses `decodeIfPresent` for Optional
    /// properties, so a record without this field decodes with nil.
    public var circuitBreaker: CircuitBreakerState? = nil
}
#endif
