#if GLK_MIGRATION_V1_0_TO_V1_1
// SharedContentMigrationReport.swift

import CorpusKit
import CorpusKitProviders
import Foundation
import MootProductIdentity
import GeniusLocusKit
import LocusKit
import OSLog
import PersistenceKit
import SynapseKit

/// The migration outcome surfaced to the caller/status surface.
public struct SharedContentMigrationReport: Sendable, Equatable {
    public let state: SharedContentMigrationState
    /// Legacy chunk rows inventoried (0 when fresh).
    public let legacyChunkCount: Int
    /// Exact legacy vector keys deleted.
    public let legacyVectorKeyCount: Int
    /// Drawers covered by the rebuild (the active list's size once the
    /// rebuild step completes).
    public let rebuiltContentCount: Int
    /// Estimated reclaimable bytes recorded at `reclaimPending`
    /// (freelist pages × page size; nil off-SQLite or pre-reclaim).
    public let estimatedReclaimableBytes: Int64?
}
#endif
