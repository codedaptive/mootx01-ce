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
    // MARK: - recallLearnedReferences

    /// Recall all non-tombstoned learned references from the estate addressed
    /// by `handle`, ordered by `filedAt` ascending.
    ///
    /// Delegates to `Estate.allLearnedReferences`.
    ///
    /// - Throws: `GeniusLocusKitError.estateQuiesced` if the estate is quiesced
    ///   or draining (no recall-generation bump);
    ///   `GeniusLocusKitError.estateNotOpen` if `handle` is stale.
    func recallLearnedReferences(_ handle: EstateHandle) async throws -> [LearnedReference] {
        try requireMountedForRead(handle)
        let estate = try estate(for: handle)
        return try await estate.allLearnedReferences()
    }
}
