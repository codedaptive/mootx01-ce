import Foundation
import CorpusKit
import EngramLib
import SubstrateTypes
import SubstrateKernel
import SubstrateML
import SynapseKit

// MARK: - TrainableEmbeddingBasis

extension LsaProvider: TrainableEmbeddingBasis {

    /// Train the LSA basis on a corpus of raw document texts.
    ///
    /// LSA's training API consumes a raw document per call (`train(document:)`
    /// tokenizes internally via the shared `TermDocumentCounts` builder, which
    /// uses `defaultKeywordTokens`), so each text is passed through unchanged —
    /// one document column per text. The `finalize()` pass then computes the
    /// TF-IDF matrix and runs the deterministic Jacobi SVD. This reproduces the
    /// exact trained+finalized state of per-document `train` + `finalize`, so a
    /// basis serialized after `trainOnCorpus` is byte-identical to the shared
    /// fixture trained on the same texts.
    public func trainOnCorpus(texts: [String]) {
        for text in texts {
            train(document: text)
        }
        finalize()
    }

    public func trainOnCorpus(
        texts: [String], budget: RetrainingBudget
    ) -> RetrainingOutcome {
        guard texts.count <= budget.maxDocuments else {
            return .skipped(.documentLimit(actual: texts.count, limit: budget.maxDocuments))
        }
        if let reason = budget.cancellationReason { return .skipped(reason) }
        for text in texts {
            if let reason = budget.cancellationReason { return .skipped(reason) }
            train(document: text)
        }
        return finalize(budget: budget)
    }

    /// Streamed-training page: the same per-document accumulation
    /// `trainOnCorpus` runs, finalization deferred to `finalizeTraining`.
    public func accumulateTraining(texts: [String]) {
        for text in texts {
            train(document: text)
        }
    }

    public func finalizeTraining() {
        finalize()
    }

    /// Reconstruct a fresh `LsaProvider` from a serialized basis, type-erased.
    /// Delegates to `init(deserializing:)`.
    public func reconstructBasis(from basis: Data) throws -> any EmbeddingProvider & Sendable {
        try LsaProvider(deserializing: basis)
    }

    /// release the in-memory SVD result and weights.
    public func releaseBasis() {
        svd = nil
        idfWeights.removeAll(keepingCapacity: false)
        basisVocab.removeAll(keepingCapacity: false)
    }

    // MARK: Maintained counts

    /// Fold one chunk's text into the maintained vocabulary + document count.
    /// LSA's accumulation consumes a raw document (`train(document:)` tokenizes
    /// internally via `TermDocumentCounts`), so the text is folded unchanged —
    /// the same per-document step `trainOnCorpus` runs, minus the finalize/SVD.
    /// The per-document TF rows are re-derived by re-tokenizing at refactor;
    /// what the counts table keeps current is the vocab + doc-count growth anchor.
    public func addToCounts(text: String) {
        counts.addDocumentForCountsAnchor(text)
    }

    /// LSA's counts blob holds only vocabulary and documentCount trigger anchors —
    /// NOT the per-document TF rows the TF-IDF matrix and Jacobi SVD require.
    /// `finalize()` needs the full per-document term-frequency input, which is
    /// re-derived by re-tokenizing the corpus at refactor time. No counts-only
    /// basis derivation is possible; this method makes no state change and returns `false`.
    ///
    /// This explicit override documents at-site why LSA cannot support
    /// counts-only refactoring, rather than relying silently on the protocol
    /// default. The caller must keep the corpus re-tokenization path.
    public func finalizeFromCounts() -> Bool { false }

    /// Maintained vocabulary size for the growth trigger.
    public var countsVocabularySize: Int { counts.vocabularySize }

    public func countsContainsTerm(_ term: String) -> Bool {
        counts.vocab[term] != nil
    }
}
