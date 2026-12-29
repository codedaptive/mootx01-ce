import CorpusKit
import EideticLib
import Foundation
import LocusKit
import SubstrateML

public extension GeniusLocusKit {
    /// Enqueue ingest jobs for every active drawer in the estate that is NOT
    /// already present in the Corpus BundleStore.
    ///
    /// The gated background worker drains each bounded pass; a pass whose queue
    /// makes no progress for `reindexStallWindow` ends only that pass's wait, and
    /// the jobs stay queued. A small delta then awaits CorpusKit's encode drain
    /// barrier within `drainWaitBudget`. The call runs the configured retrain
    /// tail after the passes finish and does not return until all of that has
    /// finished, so call it from a background task (the `moot_reindex` /
    /// `moot_palace_import` pattern), or use `reindexMissingDeferred`, which
    /// schedules that task for you. A caller holding a foreground ticket must
    /// not call this: the barrier would wait on its own ticket.
    ///
    /// **Idempotent:** drawers already in the BundleStore (identified by
    /// `Corpus.indexedSourceIDs()`) are skipped. Calling this multiple times is
    /// safe — already-indexed drawers are never double-enqueued.
    ///
    /// **Bounded per pass, auto-continued:** at most `reindexMaxJobs` (10,000 by default)
    /// drawers are enqueued per pass. One sweep up front collects the missing
    /// list, and the internal loop enqueues that list in passes of that size.
    /// The loop stops when the list is exhausted or after 1000 passes, so
    /// drawers past that ceiling are not enqueued by this call; a later call's
    /// sweep picks them up. The per-pass cap prevents a single pass from
    /// starving live captures of encode capacity. One call therefore enqueues
    /// at most 1000 × `reindexMaxJobs` drawers.
    ///
    /// **No Corpus, no-op:** if no Corpus is registered for the estate (e.g. a
    /// `.locusOnly` estate), the drawer pass returns 0 immediately.
    ///
    /// After the drawer pass, every kg-fact still owed its two span vectors
    /// is encoded (`encodeOwedFactVectors`), and retired facts still holding
    /// vectors are cleared. The fact pass needs the span encoder and the
    /// vector store, not the Corpus, so it runs on every exit of the drawer
    /// pass, including "no Corpus" and "nothing to index".
    ///
    /// With or without `among`, a drawer with no index state and no live
    /// encode job is queued, and one that already has a live job is not
    /// queued twice.
    ///
    /// - Parameters:
    ///   - handle: The estate to reindex. Must be open.
    ///   - now: The operation instant used to stamp every queued job and for the
    ///     deferred Merkle rollup. Source records and derived vectors retain each
    ///     drawer's `filedAt`; the enqueue instant does not change that data date.
    ///   - retrainTail: Whether a large delta ends in the full basis retrain.
    ///     `moot_reindex` (a caller asking) passes true; the import tails pass
    ///     false and request the retrain through `requestRetrainIfResident`
    ///     instead, so a stdio serve does only what it was asked.
    ///   - among: Limits the sweep to those drawer IDs (see
    ///     `missingDrawerChanges`); nil sweeps the whole estate.
    ///   - drainWaitBudget: How long a small delta retries the barrier while each
    ///     30 s attempt ends in a drain timeout; nil keeps retrying until the queue
    ///     empties, another error occurs or the task is cancelled. The budget is
    ///     checked between attempts, so the last attempt can exceed it.
    /// - Returns: The number of drawers enqueued by the drawer pass: the total
    ///   across all passes, at most `reindexMaxJobs` per pass.
    /// - Throws: An estate-not-open error if the handle is stale; a corpus query
    ///   error if the indexed-source-IDs query fails; an estate recall error;
    ///   `CorpusKitError.drainTimeout` only when `drainWaitBudget` is spent;
    ///   `CorpusKitError` for a queue or storage failure during the drain;
    ///   `CancellationError` if the task is cancelled during the drain.
    public func reindexMissing(
        handle: EstateHandle,
        now: Date,
        retrainTail: Bool = true,
        among: Set<String>? = nil,
        drainWaitBudget: Duration? = nil
    ) async throws -> Int {
        _ = try estate(for: handle)
        bumpRecallGeneration(handle)
        defer { bumpRecallGeneration(handle) }
        let drawers = try await reindexMissingDrawers(
            handle: handle, now: now, retrainTail: retrainTail, among: among,
            drainWaitBudget: drainWaitBudget)
        let facts = try await encodeOwedFactVectors(handle, now: now)
        if facts > 0 {
            GLKLog.kit.info(
                "reindexMissing: \(facts, privacy: .public) facts given their span vectors for estate \(handle.estateUUID, privacy: .public)")
        }
        return drawers
    }
}
