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
    /// Update one drawer's lattice anchor with explicit audit provenance.
    /// Keeps LocusKit's deterministic caller-supplied timestamp.
    func reanchorAnchor(
        _ handle: EstateHandle,
        rowID: RowID,
        toLattice: LatticeAnchor,
        changedBy: String,
        reason: String = "anchor Q-ID resolved via enrichment-proposal acceptance",
        now: Date
    ) async throws {
        try requireMounted(handle, verb: "reanchorAnchor")
        let estate = try estate(for: handle)
        do {
            try await estate.reanchorAnchor(
                rowID: rowID, toLattice: toLattice, changedBy: changedBy, reason: reason, now: now)
        } catch {
            throw remap(verb: "reanchorAnchor", estateID: handle.estateUUID.uuidString, error: error)
        }
    }
}
