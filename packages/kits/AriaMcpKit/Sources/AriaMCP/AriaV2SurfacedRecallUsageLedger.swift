import Foundation
import GeniusLocusKit
import LocusKit

/// The usage ledger the public dispatcher and the first-party provider give
/// their memory operations: a search records what it surfaced in the
/// session's `SurfacedRecallLedger`, and a later dereference of one of those
/// memories marks its recall traces used.
struct AriaV2SurfacedRecallUsageLedger: AriaV2MemoryUsageLedger {
    let surfaced: SurfacedRecallLedger
    let kit: GeniusLocusKit
    let handle: EstateHandle
    let posture: EstatePosture

    func recordSurfaced(_ memoryIDs: [UUID], estateID: UUID, callerID: String, at: Date) async {
        _ = (estateID, callerID)
        await surfaced.recordSurfaced(
            memoryIDs.map(AriaV2ArgumentDecoder.canonicalUUID),
            at: at
        )
    }

    /// Mark a surfaced row as USED, so the dreaming daemon's reward sweep
    /// assigns reward 1.0 to that drawer's trace rows.
    ///
    /// GeniusLocusKit supplies `markRecallUsed`; it does not call it. This
    /// ledger is the caller: a search records what it surfaced, and a later
    /// dereference verb reports that the caller acted on it. Without this call
    /// the reward signal is permanently zero and every consumer of it — the
    /// dreaming reward sweep, Bradley-Terry, the solver bandit — learns from
    /// an empty channel.
    ///
    /// Four conditions, each load-bearing:
    ///
    ///   1. LIVE POSTURE ONLY. The ledger still records what a search surfaced,
    ///      because that is session memory rather than estate state, but the
    ///      reward mark is a persistent write and a frozen estate takes none.
    ///   2. SURFACED IN THIS SESSION. An id the caller already knew is not a
    ///      recall the estate helped with, so it earns no reward.
    ///   3. BOTH STORAGE SPELLINGS. `markRecallUsed` matches trace rows by the
    ///      stored drawer id, and the two portable estate writers disagree on
    ///      UUID case. The ledger holds canonical lowercase; the estate may
    ///      hold either.
    ///   4. A FRESH WALL CLOCK, deliberately later than the dispatch instant.
    ///      The retention window is [now - 30 days, now], and the RecallDirector
    ///      stamps its trace rows from its own clock inside `kit.recall`, which
    ///      runs AFTER this dispatch's instant was captured. Under load that
    ///      recall can finish late enough that a trace row is newer than the
    ///      dispatch instant, which would push it past the window's upper bound
    ///      and match zero rows.
    ///
    /// Failures are silent: a reward-marking failure must never break the verb
    /// the caller actually asked for.
    func recordDereferenced(_ memoryIDs: [UUID], estateID: UUID, callerID: String, at: Date) async {
        _ = (estateID, callerID, at)
        guard posture == .live else { return }
        // Condition 4: current wall time, NOT the `at` instant threaded from
        // dispatch. See the note above — this is not an oversight.
        let rewardInstant = Date()
        for memoryID in memoryIDs {
            guard await surfaced.entry(
                for: AriaV2ArgumentDecoder.canonicalUUID(memoryID)) != nil else { continue }
            for spelling in LocusID.spellings(memoryID) {
                if let marked = try? await kit.markRecallUsed(
                    handle, target: spelling, now: rewardInstant), marked > 0 {
                    break
                }
            }
        }
    }
}
