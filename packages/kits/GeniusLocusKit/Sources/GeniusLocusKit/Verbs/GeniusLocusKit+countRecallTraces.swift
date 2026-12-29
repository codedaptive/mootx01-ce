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
    /// Count all rows in the recall_trace table for the estate addressed by
    /// `handle`. Used by estate-status reporting so trace-table growth is
    /// observable. Returns 0 on an empty table or for a stale handle.
    ///
    /// Queued recall-trace jobs are written first (`drainRecallTraces`), so
    /// the traces of every recall that replied before this call count.
    ///
    /// - Throws: `GeniusLocusKitError.estateNotOpen` if `handle` is stale.
    func countRecallTraces(_ handle: EstateHandle) async throws -> Int {
        let estate = try estate(for: handle)
        // Queued traces count as written: drain the recall-trace stream first.
        await drainRecallTraces(handle)
        do {
            return try await estate.countRecallTraces()
        } catch {
            throw remap(verb: "countRecallTraces", estateID: handle.estateUUID.uuidString, error: error)
        }
    }
}
