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
    /// Count raw rows in the `drawers` table via SQL `COUNT(*)`, bypassing
    /// all decode logic. Corrupt rows (e.g. a poison timestamp) are still
    /// counted. Used by the vault-export fail-loud path to distinguish
    /// "estate is genuinely empty" from "recall returned 0 because all rows
    /// are corrupt." Delegates to `Estate.countDrawerRows()`.
    func countDrawerRows(_ handle: EstateHandle) async throws -> Int {
        let estate = try estate(for: handle)
        do {
            return try await estate.countDrawerRows()
        } catch {
            throw remap(verb: "countDrawerRows", estateID: handle.estateUUID.uuidString, error: error)
        }
    }
}
