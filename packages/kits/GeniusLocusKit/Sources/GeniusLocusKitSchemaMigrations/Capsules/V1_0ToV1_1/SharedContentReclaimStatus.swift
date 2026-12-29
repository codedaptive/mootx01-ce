#if GLK_MIGRATION_V1_0_TO_V1_1
// SharedContentReclaimStatus.swift

import CorpusKit
import CorpusKitProviders
import Foundation
import MootProductIdentity
import GeniusLocusKit
import LocusKit
import OSLog
import PersistenceKit
import SynapseKit

/// Migration/reclaim status for the estate status/admin surface
/// (`sharedContentReclaimStatus`). All fields are nil-tolerant so the one
/// shape serves fresh estates (no record), mid-migration estates, and
/// completed estates.
public struct SharedContentReclaimStatus: Sendable, Equatable {
    /// The persisted migration state; nil when no record exists (a fresh
    /// estate that never ran detection).
    public let state: SharedContentMigrationState?
    /// The estimate captured at `reclaimPending` (freelist pages × page
    /// size at that moment).
    public let estimatedReclaimableBytes: Int64?
    /// Filesystem bytes the completed maintenance pass actually released.
    public let reclaimedBytes: Int64?
    /// LIVE estimate from the storage maintenance surface (freelist + WAL
    /// bytes right now); nil when the backend has no maintenance surface.
    public let liveReclaimableBytes: Int64?
}
#endif
