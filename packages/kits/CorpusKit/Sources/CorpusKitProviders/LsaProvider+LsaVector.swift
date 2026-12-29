// LsaProvider+LsaVector.swift
//
// The LSA query fold-in (provider: LsaProvider.swift).
//
// ## Query folding-in formula
//
// After SVD: Mᵀ = U Σ Vᵀ → Mᵀᵀ = M = V Σ Uᵀ.
// A new query vector q (in term-frequency space) folds into the
// latent semantic space as:
//   q_lsa = Σ^{-1} Vᵀ q    (k-dim)
// where Vᵀ is k×terms from the SVD.
//
// In the implementation:
//   - `Vt` from JacobiSVD is k×n (k rows, n=vocabSize columns)
//   - each row Vt[r] is the r-th right singular vector (length n)
//   - for a query with TF-IDF weights tfidf_q[t] at position t
//     in the vocabulary:
//       q_lsa[r] = (1 / Σ[r]) * sum_t( Vt[r][t] * tfidf_q[t] )
//   - result is L2-normalised.

import Foundation
import CorpusKit
import EngramLib
import SubstrateTypes
import SubstrateKernel
import SubstrateML
import SynapseKit

extension LsaProvider {

    /// Compute the LSA embedding vector for `text` using the fold-in formula.
    ///
    /// Returns nil (→ Engram.zero / []) when:
    ///   - finalize() not called yet
    ///   - text is empty or tokenizes to nothing
    ///   - all tokens are OOV
    ///   - all singular values are zero
    func lsaVector(for text: String) -> [Float]? {
        guard let svdResult = svd else { return nil }
        guard !text.isEmpty else { return nil }

        let terms = defaultKeywordTokens(text)
        guard !terms.isEmpty else { return nil }

        let k = svdResult.rank
        // Query projection keys on the REDUCED basis vocab, not the
        // full counts vocab. Reduced-set terms map to their column; OOV terms
        // (outside top-K) contribute nothing and are covered by RI.
        let vocabSize = basisVocab.count

        // Compute the TF-IDF vector for the query text.
        // tf(t) = log(1 + raw_count(t)) * idf(t)
        // Terms not in the reduced vocab are OOV and contribute nothing.
        var rawCounts: [Int: Int] = [:]
        var hasInVocab = false
        for term in terms {
            if let idx = basisVocab[term] {
                rawCounts[idx, default: 0] += 1
                hasInVocab = true
            }
        }
        guard hasInVocab else { return nil }

        // Build the sparse TF-IDF query vector.
        var queryTfIdf: [Float] = [Float](repeating: 0, count: vocabSize)
        for (termIdx, count) in rawCounts {
            let tf = log(1 + Float(count))
            let tfidf = tf * (termIdx < idfWeights.count ? idfWeights[termIdx] : 0)
            queryTfIdf[termIdx] = tfidf
        }

        // Fold-in formula: queryVec[r] = (1 / σ_r) * dot(Vt[r], queryTfIdf)
        // Both singular values and Vt rows are from JacobiSVD.
        // Singular values below eps are skipped (zero singular value means
        // the latent direction is undefined).
        let sigmaEps: Float = 1e-9
        var queryVec = [Float](repeating: 0, count: k)
        var hasNonZero = false
        for r in 0..<k {
            let sigma = svdResult.singularValues[r]
            if sigma < sigmaEps { continue }
            // dot product: Vt[r] · queryTfIdf
            // Both vectors have length vocabSize.
            var dot: Float = 0
            let vtRow = svdResult.Vt[r]
            for j in 0..<vocabSize {
                dot += vtRow[j] * queryTfIdf[j]
            }
            queryVec[r] = dot / sigma
            if queryVec[r] != 0 { hasNonZero = true }
        }
        guard hasNonZero else { return nil }

        // L2-normalise using the substrate's conformance-gated primitive.
        // FloatVecOps.l2Normalize returns the input unchanged if norm == 0
        // (zero vector stays zero — honest no-signal).
        let normalised = FloatVecOps.l2Normalize(queryVec)
        // Post-normalise zero check: if all components are zero,
        // return nil so the caller gets honest no-signal.
        let allZero = normalised.allSatisfy { $0 == 0 }
        return allZero ? nil : normalised
    }
}
