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
    // MARK: - drawers(in:carryingLineages:)

    /// Every drawer row, fully hydrated and of any state, carrying one of
    /// `lineageIDs` in the estate addressed by `handle`. An indexed lookup of
    /// only the asked lineages (`LocusKit.Estate.drawers(carryingLineages:)`),
    /// so the cost is O(rows carrying them), never O(estate).
    ///
    /// The B-1-compliant GLK passthrough VaultKit's resumable JSON import
    /// reads already-present records through.
    ///
    /// - Throws: `GeniusLocusKitError.estateNotOpen` if `handle` is stale;
    ///   `GeniusLocusKitError.estateQuiesced` if the estate is quiesced or draining;
    ///   any LocusKit failure propagated from the store lookup.
    func drawers(
        in handle: EstateHandle, carryingLineages lineageIDs: [UUID]
    ) async throws -> [Drawer] {
        let estate = try estate(for: handle)
        try requireMountedForRead(handle)
        return try await estate.drawers(carryingLineages: lineageIDs)
    }
}
