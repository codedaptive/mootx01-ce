// TrainableEmbeddingBasis+Defaults.swift
//
// Default implementations of the optional `TrainableEmbeddingBasis` requirements.

import Foundation

public extension TrainableEmbeddingBasis {

    func trainOnCorpus(texts: [String], budget: RetrainingBudget) -> RetrainingOutcome {
        guard texts.count <= budget.maxDocuments else {
            return .skipped(.documentLimit(actual: texts.count, limit: budget.maxDocuments))
        }
        if let reason = budget.cancellationReason { return .skipped(reason) }
        trainOnCorpus(texts: texts)
        if let reason = budget.cancellationReason { return .skipped(reason) }
        return .completed
    }

    /// Default: no term decomposition. The provider is persisted as one blob,
    /// which is correct for every provider whose counts do not scale with
    /// vocabulary size.
    func decomposeCounts() -> (header: Data, terms: [(term: String, vector: Data)])? { nil }

    /// Default: unsupported. Reaching this means a caller tried to rehydrate
    /// term rows for a provider that never emits them, which is a wiring bug
    /// rather than bad data.
    func restoreCounts(header: Data, terms: [(term: String, vector: Data)]) throws {
        throw CorpusKitError.decodingFailure(
            "provider does not support term-decomposed counts")
    }

    /// Synthetic/test providers that do not expose a vocabulary conservatively
    /// treat every term as novel. Production distributional providers override
    /// this with their exact maintained-vocabulary lookup.
    func countsContainsTerm(_ term: String) -> Bool { false }

    /// Default: counts-only finalization is not supported. A conformer that
    /// has not explicitly audited its counts payload and confirmed it is
    /// sufficient to derive a byte-identical basis (the digest-gate acceptance
    /// contract) must not be silently eligible. Providers that CAN derive their
    /// basis from counts alone (RandomIndexing) override this with `true`
    /// after the finalize pass completes; LSA keeps the default because
    /// its per-document TF input is not persisted in the counts blob.
    func finalizeFromCounts() -> Bool { false }

    /// Default: delta-fold after restore is not safe. Providers whose accumulation
    /// is order-sensitive (float in-place, e.g. RandomIndexing) or whose counts
    /// blob does not fully determine the basis (LSA) keep this default.
    /// A provider whose accumulation is integer count maps may override to `true`.
    var countsDeltaFoldSafe: Bool { false }
}
