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
    // MARK: - recallAssociations

    /// Recall all non-tombstoned associations from the estate addressed by
    /// `handle`, ordered by `filedAt` ascending.
    ///
    /// Delegates to `Estate.allAssociations`.
    ///
    /// - Throws: `GeniusLocusKitError.estateNotOpen` if `handle` is stale.
    func recallAssociations(_ handle: EstateHandle) async throws -> [Association] {
        let estate = try estate(for: handle)
        return try await estate.allAssociations()
    }
}
