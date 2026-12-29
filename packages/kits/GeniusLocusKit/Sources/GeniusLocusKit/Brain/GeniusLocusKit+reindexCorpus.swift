import Foundation
import CorpusKit
import LocusKit
import QueueKit

public extension GeniusLocusKit {

    /// The document backstop for the LSA retrain; see `retrainingBudget()`. Read
    /// by the estate ping to declare a degraded estate.
    public static let lsaRetrainingDocumentBackstop = 10_000_000

    /// Rebuild every derived lane of the estate's corpus (BM25 and dense)
    /// from the current content.
    ///
    /// Returns `true` for a full retrain and `false` when a backstop was
    /// reached and the serving basis was kept (DEGRADED). Callers that track
    /// a vocabulary baseline (`NeuronKit.DreamingDaemon`'s ALPHA/THETA cycles)
    /// MUST NOT advance it on `false` — the vocabulary drift the backstop was
    /// hit under must still be there on the next cycle, not silently accepted
    /// as caught up. Also recorded on `lastReindexCompleted[handle]`, which
    /// the resident's `enqueueOwedDuties` reads: after a degraded retrain it
    /// does not queue the retrain again on this open.
    ///
    /// A Brain-layer operation: the dreaming daemon reaches it through the
    /// `CorpusGrowthProbe` seam (B-1), never by calling CorpusKit directly.
    /// It runs to completion before the daemon's cycle returns. Other actor
    /// work, an ingest drain included, can interleave at the await on the
    /// corpus retrain; a census fold made there is caught by the outcome
    /// record, which then leaves the retrain debt to be counted fresh.
    ///
    /// Returns `true` without work when no Corpus is registered for `handle`
    /// (`.locusOnly` estates).
    ///
    /// - Parameters:
    ///   - handle: The open estate whose Corpus to retrain. Must be in the registry.
    ///   - now: Deterministic timestamp for the basis `trained_at` stamp and the
    ///     re-embedded vectors' filing timestamps, supplied by the caller.
    /// - Throws: `GeniusLocusKitError.estateNotOpen` if the handle is stale,
    ///   or is closed (or closed and reopened) during the retrain or a queued
    ///   provider training; a `CorpusKitError` if the retrain or re-embed
    ///   fails; the error of a queued provider training that fails.
    @discardableResult
    func reindexCorpus(handle: EstateHandle, now: Date) async throws -> Bool {
        let openGeneration = derivedRebuildGenerations[handle] // read before any await
        // A recall's cached fetch never outlives this write: the generation is
        // raised at entry and exit, a throw included.
        basisRetrainBegan(handle)
        defer { basisRetrainEnded(handle) }
        guard registry[handle] != nil else {
            throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
        }
        guard let corpus = corpusKits[handle] else {
            // No Corpus registered — LocusOnly estate; nothing to reindex,
            // nothing was skipped.
            recordRetrainOutcome(handle, completed: true)
            return true
        }
        // moot_rebuild_status span: the basis retrain + re-embed window.
        let span = openDerivedRebuildSpan(handle)
        defer { closeDerivedRebuildSpan(handle, span) }
        // Backstops against the absurd, not working limits (`retrainingBudget`).
        let budget = retrainingBudget()
        // Each progress report is recorded through the estate's box, in
        // order, on the corpus executor (moot_rebuild_status reads the latest,
        // the host observer logs each one).
        let progressBox = rebuildProgressBox(handle)
        let report = try await corpus.reindex(now: now, budget: budget) { progress in
            progressBox.record(progress)
        }
        // Reaching a backstop keeps the serving basis and vectors and is an
        // error-level event: the estate is degraded until it is looked at.
        // Scoped LSA is maintained independently at every ALPHA/THETA
        // opportunity. RI drift must not force every wing to retrain.
        let completed = report.skippedModelIDs.isEmpty
        if !completed {
            GLKLog.kit.error(
                "reindexCorpus: LSA retraining DEGRADED, a backstop was reached and the serving basis was kept: \(String(describing: report.skippedModelIDs), privacy: .public)")
        }
        // A close during the retrain dropped this estate's outcome and census;
        // recording now would leave them behind for an estate that is gone, or
        // hand this open's outcome to the next one.
        guard isStillOpen(handle, since: openGeneration) else {
            throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
        }
        recordRetrainOutcome(handle, completed: completed)
        defer {
            if completed, isStillOpen(handle, since: openGeneration) { dutyBatchRan(.retrainBasis, in: handle) }
        }
        _ = try await drainProviderTraining(corpus, in: handle, since: openGeneration, now: now)
        return completed
    }
}
