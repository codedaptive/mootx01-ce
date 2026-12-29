import Foundation
import CorpusKit
import LocusKit
import SubstrateKernel
import SubstrateTypes
import SynapseKit

extension GeniusLocusKit {
    /// The retired-fact sweep: up to `limit` retired facts still holding
    /// vectors (bit 14 set), read in id order after `afterFactID`, have their
    /// rows deleted under every encoder lane and the bit cleared. A failed
    /// delete leaves the bit set, so a later sweep retries it.
    ///
    /// - Returns: the holders reclaimed and failed, how many were read, and
    ///   the last id read (nil when none was), which the caller's cursor
    ///   moves to.
    func reclaimRetiredFactVectors(
        _ handle: EstateHandle, store: VectorStore, limit: Int, afterFactID: String?
    ) async throws -> (reclaimed: Int, failed: Int, read: Int, lastID: String?) {
        var reclaimed = 0, failed = 0
        let holders = try await estate(for: handle).retiredFactVectorHolders(
            limit: limit, afterFactID: afterFactID)
        for factID in holders {
            do {
                try await deleteFactVectors(handle, store: store, factID: factID)
                reclaimed += 1
            } catch {
                failed += 1
                GLKLog.kit.warning("factVectors: delete for retired fact=\(factID, privacy: .public) failed (\(error, privacy: .public)) — bit stays set, retried by a later sweep")
            }
        }
        return (reclaimed, failed, holders.count, holders.last)
    }
}
