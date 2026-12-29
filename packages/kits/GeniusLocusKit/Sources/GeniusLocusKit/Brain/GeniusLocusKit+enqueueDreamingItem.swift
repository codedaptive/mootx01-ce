import Foundation
import QueueKit
import LocusKit

internal extension GeniusLocusKit {
    /// Enqueue a dreaming item for the surfaced drawer set, if the set qualifies.
    ///
    /// Guard (spec §12.2): enqueue only when the deduplicated drawer id set has
    /// ≥ 2 distinct ids (a single drawer makes no pair). Fewer than 2 → no job,
    /// `.skipped`.
    ///
    /// On success: one `Job` with `stream_id = "dreaming"` is committed to the
    /// estate's queue.sqlite (or transient backend). One item per recall call.
    /// The mount, stamp and send are `sendRecallQueueJob`'s; a failure there is
    /// logged and returned as `.failed`, never thrown: recall must never fail
    /// because the dreaming side-effect failed.
    ///
    /// `now` is the caller's wall-clock snapshot (Date). No Date() call inside
    /// this engine — determinism rule per GENIUSLOCUSKIT_SPEC I-8.
    ///
    /// - Parameters:
    ///   - drawers: The drawers surfaced by the recall. Order is preserved in the
    ///     payload (result order = deterministic).
    ///   - handle: The estate the recall ran against. Must be open.
    ///   - now: The wall-clock instant at which the recall completed.
    /// - Returns: `.queued`, `.skipped` (fewer than two distinct ids) or `.failed`.
    @discardableResult
    func enqueueDreamingItem(drawers: [Drawer], handle: EstateHandle, now: Date) async -> QueuedJobOutcome {
        // Deduplicate ids while preserving result order (first occurrence wins).
        var seen = Set<String>()
        let distinctIds = drawers.map(\.id).filter { seen.insert($0).inserted }
        guard distinctIds.count >= 2 else { return .skipped }
        // recallEventId groups this co-recalled set in the drainer; the same
        // 32-hex JobID shape keeps the drainer's format consistent.
        let item = DreamingItem(recallEventId: JobID.generate().rawValue, drawerIds: distinctIds)
        return await sendRecallQueueJob(stream: "dreaming", payload: item, handle: handle, now: now)
    }
}
