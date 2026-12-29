#if GLK_MIGRATION_V1_0_TO_V1_1
// SharedContentMigrationState.swift

import CorpusKit
import CorpusKitProviders
import Foundation
import MootProductIdentity
import GeniusLocusKit
import LocusKit
import OSLog
import PersistenceKit
import SynapseKit

// MARK: - State machine

/// The durable migration states, in order.
public enum SharedContentMigrationState: String, Sendable, Codable, CaseIterable {
    case discovered
    case canonicalValidated
    case legacyInventoryCaptured
    case legacyDerivedCleared
    case legacySchemaRetired
    case drawerIndexRebuilt
    case basesTrained
    case providersCovered
    case verified
    case reclaimPending
    case complete

    /// Ordinal for resume comparisons (declaration order).
    var ordinal: Int { Self.allCases.firstIndex(of: self)! }
}
#endif
