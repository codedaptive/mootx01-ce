import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import CryptoKit
import CorpusKit
import EngramLib
import FactExtractionKit
import LocusKit
import PersistenceKit
import SynapseKit
import SubstrateTypes

public extension GeniusLocusKit {
    // MARK: - tombstonedLineageIDs

    /// The set of lineage IDs whose drawer rows have been permanently erased
    /// (tombstoned via the `expunge` verb — cluster C: `tombstonedAt IS NOT NULL`).
    ///
    /// Delegates to `Estate.tombstonedLineageIDs()` → `DrawerStore.tombstonedLineageIDs()`,
    /// which uses a storage-tier `.isNotNull` predicate on `tombstonedAt` and reads the
    /// `lineageID` column directly from raw rows — it does NOT parse `tombstonedAt` as a
    /// timestamp. Cluster C membership is the presence of a tombstone time, not its
    /// value, so a presence predicate answers it with no decode of the column at all.
    ///
    /// The recall pipeline's `liveRows` pre-filters `tombstonedAt == nil`, so cluster C
    /// rows are invisible to any `recall`-based query. This method surfaces them through
    /// the storage predicate path that bypasses the recall pipeline.
    ///
    /// This is the B-1-compliant GLK passthrough: VaultKit reaches tombstoned rows
    /// through GeniusLocusKit, never by importing LocusKit's DrawerStore directly.
    ///
    /// - Throws: `GeniusLocusKitError.estateNotOpen` if `handle` is stale;
    ///   any LocusKit failure propagated from `DrawerStore.tombstonedLineageIDs`.
    func tombstonedLineageIDs(_ handle: EstateHandle) async throws -> Set<UUID> {
        let estate = try estate(for: handle)
        return try await estate.tombstonedLineageIDs()
    }
}
