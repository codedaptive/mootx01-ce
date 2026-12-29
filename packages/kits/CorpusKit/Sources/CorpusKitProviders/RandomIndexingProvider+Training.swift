import Foundation
import CorpusKit
import EngramLib
import SubstrateTypes
import SubstrateKernel
import SynapseKit
import SubstrateML

extension RandomIndexingProvider {

    // MARK: Training

    /// Construct an explicit RI representation. Defaults continue to use the
    /// original FP32/2048 identity; alternate profiles require opt-in registration.
    public convenience init(representation: RIRepresentation) {
        self.init(modelID: representation.modelID, modelVersion: representation.modelVersion)
    }

    /// Train on one document: accumulate co-occurrence context vectors and
    /// the document-frequency table.
    ///
    /// For each term at position i in `terms`, add the index vector of
    /// each neighbour within [i−window, i+window] to the target term's
    /// context vector. Every distinct term in the call counts once toward
    /// its document frequency, and the call counts as one document (an
    /// empty call is not a document). Training is additive — multiple
    /// `train` calls extend the same vocabulary, enabling streaming updates
    /// over a growing estate. Call `finalize()` after the last document.
    ///
    /// - Parameters:
    ///   - terms: Lowercased, tokenized term sequence for one document.
    ///   - window: Co-occurrence window radius (default: riWindow = 4).
    ///
    /// - Note: Deterministic: the result depends only on the terms and
    ///   the window; the method reads no clock.
    public func train(terms: [String], window: Int = riWindow) {
        let n = terms.count
        guard n > 0 else { return }
        // Document frequency: one document per call, each distinct term once.
        counts.addDocumentTerms(terms)
        isFinalized = false
        // Precompute each position's index vector ONCE; each position's
        // (deterministic) index vector is needed for every neighbour pair
        // within the window, and computing it once per position keeps the
        // accumulation bit-identical to a per-pair recomputation.
        let idxVecs = terms.map { riIndexVector(term: $0, dimensions: dimensions) }
        for (i, target) in terms.enumerated() {
            // Context: every term within ±window positions, excluding self.
            let lo = max(0, i - window)
            let hi = min(n - 1, i + window)
            // No neighbours (the window collapses to {i}) → leave vocab untouched.
            // A neighbourless term stays OOV in the vector table (its document
            // frequency is still counted above).
            if hi <= lo { continue }
            // Bind the target's context vector ONCE per position, accumulate every
            // neighbour into the local copy (neighbours in ascending j order), then
            // write back once. Accumulation order is what fixes the float bits.
            var cv = vocab[target] ?? [Float](repeating: 0, count: dimensions)
            for j in lo...hi where j != i {
                let neighbourIndex = idxVecs[j]
                for d in 0..<dimensions {
                    cv[d] += neighbourIndex[d]
                }
            }
            vocab[target] = cv
        }
    }

    /// Fit the pooling state from the accumulated training counts: the
    /// smoothed IDF of every vocabulary term and the unit corpus-mean
    /// direction `l2Normalize(Σ_t df(t)·idf(t)·cv(t))`.
    ///
    /// A pure function of (`vocab`, document frequencies, document count),
    /// so two finalizations over identical accumulated state produce
    /// identical tables, and the counts path (restore counts → finalize)
    /// yields the same basis bytes as the corpus path. Idempotent; must be
    /// called after the last `train` and before any embed.
    public func finalize() {
        var idf: [String: Float] = [:]
        idf.reserveCapacity(vocab.count)
        for term in vocab.keys {
            idf[term] = counts.inverseDocumentFrequency(of: term)
        }
        idfTable = idf
        meanDirection = DistributionalPooling.meanDirection(
            vectors: vocab,
            idf: idfTable,
            documentFrequency: { counts.documentFrequency(of: $0) },
            dimension: dimensions)
        isFinalized = true
    }
}
