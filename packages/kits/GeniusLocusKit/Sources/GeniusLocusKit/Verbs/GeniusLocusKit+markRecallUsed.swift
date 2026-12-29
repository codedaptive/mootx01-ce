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
    // MARK: - markRecallUsed

    /// Mark recall-trace rows for a drawer target as used within the trace
    /// retention window ending at `now`.
    ///
    /// Per the trace-reward design (DESIGN_TRACE_REWARD_2026-06-12):
    /// ARIA observes that a surfaced drawer was subsequently dereferenced by
    /// the external consumer (a later `withdraw`, `mutate`, `confirm`, `move`,
    /// `link`, or `connection_map` tool call referencing the same id). ARIA
    /// calls this GLK verb to record that experience. The window is
    /// `[now - traceRetention, now]` so any live trace row for that drawer
    /// is caught regardless of which tick it was written on.
    ///
    /// Queued recall-trace jobs are written first (`drainRecallTraces`), so
    /// the traces of every recall that replied before this call count.
    ///
    /// Layer discipline (Interface Rule): ARIA must NOT reach around GLK into
    /// LocusKit. This pass-through is the correct boundary: ARIA → GLK →
    /// LocusKit.
    ///
    /// - Parameters:
    ///   - handle: the estate the drawer lives in. Must be open in this kit.
    ///   - target: the drawer id whose live trace rows to mark used.
    ///   - now:    the current wall time, supplied deterministically by the caller.
    /// - Returns: number of rows whose `used` bit was flipped (0 if none
    ///            or all already marked).
    /// - Throws: `GeniusLocusKitError.estateNotOpen` if `handle` is stale.
    @discardableResult
    func markRecallUsed(_ handle: EstateHandle, target: RowID, now: Date) async throws -> Int {
        let estate = try estate(for: handle)
        // Queued traces count as written: drain the recall-trace stream first.
        await drainRecallTraces(handle)
        // Window: [now - traceRetention, now]. traceRetention mirrors the
        // 30-day prune window in the dreaming daemon so any still-live trace
        // row for that drawer is within scope. Using the full retention window
        // is simpler and matches the design memo § 3 recommendation.
        let since = now.addingTimeInterval(-GeniusLocusKit.traceRetentionSeconds)
        do {
            return try await estate.markRecallTracesUsed(target: target, since: since, now: now)
        } catch {
            throw remap(verb: "markRecallUsed", estateID: handle.estateUUID.uuidString, error: error)
        }
    }
}
