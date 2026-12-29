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
    // MARK: - recallDiaryEntries

    /// Recall all non-tombstoned diary entries from the estate addressed by
    /// `handle`, ordered by `filedAt` ascending.
    ///
    /// Delegates to `Estate.allDiaryEntries`.
    ///
    /// - Throws: `GeniusLocusKitError.estateNotOpen` if `handle` is stale.
    func recallDiaryEntries(_ handle: EstateHandle) async throws -> [DiaryEntry] {
        let estate = try estate(for: handle)
        return try await estate.allDiaryEntries()
    }
}
