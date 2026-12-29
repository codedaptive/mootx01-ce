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
    // MARK: - occupiedLineageIDs

    /// Which of `lineageIDs` the estate addressed by `handle` already carries:
    /// a lineage is occupied when any drawer row of any kind (live, withdrawn,
    /// erased, absorbed) carries it. An indexed lookup of only the asked
    /// lineages (`LocusKit.Estate.occupiedLineageIDs(among:)`), so the cost
    /// is O(asked lineages), never O(estate).
    ///
    /// The B-1-compliant GLK passthrough VaultKit's JSON-import resume
    /// check reaches the store through.
    ///
    /// - Throws: `GeniusLocusKitError.estateNotOpen` if `handle` is stale;
    ///   `GeniusLocusKitError.estateQuiesced` if the estate is quiesced or draining;
    ///   any LocusKit failure propagated from the store lookup.
    func occupiedLineageIDs(
        _ handle: EstateHandle, among lineageIDs: [UUID]
    ) async throws -> LineageOccupancy {
        let estate = try estate(for: handle)
        try requireMountedForRead(handle)
        return try await estate.occupiedLineageIDs(among: lineageIDs)
    }
}
