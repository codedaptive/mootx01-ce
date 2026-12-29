// CorpusContentEngine+SubSpanScoring.swift
// Sub-span max-cosine scoring.
import EngramLib
import Foundation
import MootProductIdentity
import IntellectusLib
import OSLog
import PersistenceKit
import PersistenceKitSQLite
import QueueKit
import SubstrateTypes
import SynapseKit
import Synchronization

extension CorpusContentEngine {
    // MARK: - Sub-span max-cosine scoring

    /// Score a candidate set at sub-span granularity (transient) under a budget.
    ///
    /// Delegates to `SubSpanScoring.score(query:candidateIDs:source:provider:budget:)`,
    /// passing the engine's own `source` (the `CorpusContentSource` — works for
    /// BOTH standalone `CorpusDocumentStore` and GLK's LocusKit-backed adapter)
    /// and the DEFAULT slot's provider.
    ///
    /// Sub-span vectors are computed on the fly and DISCARDED — zero persistence.
    /// Compute is bounded by `budget` (a per-record byte cap and an aggregate
    /// window budget), not by the candidate set or the corpus; `candidateIDs`
    /// is a priority order the budget serves front first.
    ///
    /// - Parameters:
    ///   - query: The query text to score against.
    ///   - candidateIDs: Content IDs in priority order.
    ///   - budget: The work bound (default `SubSpanBudget.default`).
    /// - Returns: The scores (max-cosine ∈ [0,1] per scored candidate), the
    ///   truncation flag, the unscored ids and the window count.
    public func scoreSubSpans(
        query: String,
        candidateIDs: [CorpusContentID],
        budget: SubSpanBudget = .default
    ) async -> SubSpanScoringOutcome {
        await SubSpanScoring.score(
            query: query,
            candidateIDs: candidateIDs,
            source: source,
            provider: slots[0].provider,
            budget: budget)
    }
}
