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
    // MARK: - recallProposals

    /// Recall all proposals from the estate addressed by `handle`, ordered
    /// by `filedAt` ascending.
    ///
    /// Delegates to `Estate.allProposals`.
    ///
    /// - Throws: `GeniusLocusKitError.estateNotOpen` if `handle` is stale.
    func recallProposals(_ handle: EstateHandle) async throws -> [Proposal] {
        let estate = try estate(for: handle)
        return try await estate.allProposals()
    }
}
