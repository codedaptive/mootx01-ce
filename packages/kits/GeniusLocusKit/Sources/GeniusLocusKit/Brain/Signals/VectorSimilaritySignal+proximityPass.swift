import Foundation
import LocusKit
import SynapseKit
import CorpusKit

extension VectorSimilaritySignal {
    // MARK: - Proximity pass

    /// Execute one proximity scan pass: sample probe drawer IDs, find
    /// nearby neighbours, deduplicate pairs, emit AssociateFrames.
    ///
    /// The two-lane kNN scan is delegated to `ProximityScanCore.candidates`
    /// (shared with `GeniusLocusKit.associateSweep`) so the scan logic
    /// lives in exactly one place.
    ///
    /// If `edgeChecker` is provided, pairs with a persisted association
    /// are filtered out before emission.
    static func proximityPass(
        vectorStore: VectorStore,
        modelID: String,
        proximityThreshold: Int,
        probeLimit: Int,
        corpus: CorpusContentEngine?,
        live: LiveContentFilter,
        edgeChecker: AssociationEdgeChecker?,
        context: SignalContext
    ) async -> [SignalEmission] {
        var emissions: [SignalEmission] = []

        let itemIDs: [String]
        do {
            // Newest-first probe sample bounded by `probeLimit`; the window is
            // one-sided (see the type doc). A CorpusKit-tombstoned drawer is
            // not a probe.
            itemIDs = try await live.live(vectorStore.recentItemIDs(limit: probeLimit))
        } catch {
            emissions.append(.diagnostic(DiagnosticReport(
                title: "vector_similarity.scan.summary",
                detail: "probe-source scan failed: \(error); signal=\(context.signalID.rawValue)",
                observedAt: context.now)))
            return emissions
        }

        // Two-lane kNN scan via shared core (also used by associateSweep verb).
        // ProximityScanCore.candidates applies within-pass symmetric pair dedup
        // and returns unique (a, b) candidates.
        let candidatePairs = await ProximityScanCore.candidates(
            in: vectorStore,
            itemIDs: itemIDs,
            modelID: modelID,
            proximityThreshold: proximityThreshold,
            corpus: corpus,
            live: live,
            neighboursPerProbe: ProximityScanCore.neighboursPerProbe
        ).pairs

        // Filter out pairs that already have a
        // persisted association. The DB-level INSERT-OR-IGNORE in
        // `addAssociation` is the primary correctness guard; this check
        // reduces churn (frame construction, queue writes, verb dispatch)
        // for unchanged vector neighborhoods every 300 seconds.
        // edgeChecker is fail-open: a transient error returns false so
        // a valid new pair is never permanently suppressed.
        var emittablePairs = candidatePairs
        if let check = edgeChecker {
            var filtered: [(a: String, b: String)] = []
            for pair in candidatePairs {
                let alreadyPersisted = await check(pair.a, pair.b)
                if !alreadyPersisted {
                    filtered.append(pair)
                }
            }
            emittablePairs = filtered
        }

        for pair in emittablePairs {
            // weight: 0.0 — the association row has no weight column; the
            // associate verb accepts and discards the field.
            emissions.append(.associate(AssociationFrame(
                a: pair.a,
                b: pair.b,
                weight: 0.0)))
        }

        emissions.append(.diagnostic(DiagnosticReport(
            title: "vector_similarity.scan.summary",
            detail: "5-minute proximity pass found \(candidatePairs.count) candidate pair(s), emitting \(emittablePairs.count); signal=\(context.signalID.rawValue)",
            observedAt: context.now)))

        return emissions
    }
}
