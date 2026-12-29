// LsaProvider+Finalize.swift
//
// The budgeted LSA finalization: TF-IDF matrix and Jacobi SVD (provider:
// LsaProvider.swift).
//
// ## TF-IDF weighting
//
//   tf(t, d)  = log(1 + raw_count(t, d))    — log-smoothed raw count
//   idf(t)    = log((N + 1) / (df(t) + 1))  — add-1-smoothed IDF
//   tfidf(t,d) = tf(t, d) * idf(t)
//
// The IDF denominator uses the same +1 smoothing on both sides so OOV
// terms at query time (df=0) get idf = log((N+1)/1) > 0, which is
// intentional — an unseen query term is informative. This formula is
// identical in both ports (verified by canonical vectors).
//
// NOTE: The TF-IDF computation uses natural logarithm (Swift log(),
// Rust f32::ln()), which is identical between the two ports because
// the Swift Foundation `log` function is logf under the hood for f32.
// The canonical conformance test pins the bit patterns so any platform
// divergence is immediately caught.

import Foundation
import CorpusKit
import EngramLib
import SubstrateTypes
import SubstrateKernel
import SubstrateML
import SynapseKit

// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// JacobiSVD:   SubstrateML.JacobiSVD.decompose (deterministic, cross-port)
// FloatSimHash: SubstrateML.FloatSimHash.project
// FloatVecOps: SubstrateKernel.FloatVecOps.l2Normalize
//
// These are conformance-gated substrate primitives. Using them here
// guarantees bit-identity with the Rust port and with the canonical
// test vectors.
// ─────────────────────────────────────────────────────────────────

extension LsaProvider {

    /// Finalize within the caller's document, sweep, deadline, and task-
    /// cancellation budget. Cancellation is checked inside the Jacobi sweep so
    /// a resident retrain does not have to wait for the full factorization.
    @discardableResult
    public func finalize(budget: RetrainingBudget) -> RetrainingOutcome {
        let N = counts.documentCount
        guard N <= budget.maxDocuments else {
            return .skipped(.documentLimit(actual: N, limit: budget.maxDocuments))
        }
        if let reason = budget.cancellationReason { return .skipped(reason) }
        guard N > 0, counts.vocabularySize > 0 else { return .completed }

        // Freeze the selected vocabulary for factorization and query projection.
        // Above the cap, selection bounds the dense matrix by dropping terms;
        // scoped wing builds use the full vocabulary and a separate cell budget.
        // `vocabSize` below is the selected column count; the SVD keys on it.
        let reduced = selectReducedVocabulary(
            vocab: counts.vocab,
            dfCounts: counts.dfCounts,
            documentCount: N,
            cap: reducedVocabCap
        )
        basisVocab = reduced.termToColumn
        let vocabSize = reduced.size
        guard vocabSize > 0 else { svd = nil; idfWeights = []; return .completed }

        // IDF over REDUCED columns, using the full-corpus df (informativeness is
        // corpus-wide), through the one smoothed IDF every distributional
        // provider shares: idfWeights[col] = max(0, ln((N+1)/(df+1))).
        idfWeights = [Float](repeating: 0, count: vocabSize)
        for (fullIdx, col) in reduced.fullIndexToColumn {
            idfWeights[col] = smoothedInverseDocumentFrequency(
                documentFrequency: counts.dfCounts[fullIdx] ?? 0, documentCount: N)
        }

        // Build the TF-IDF matrix M (numDocs × K, row-major). Map each doc's TF
        // entries whose term is in the reduced vocab to its reduced column;
        // full-vocab terms outside the reduced set are dropped.
        var M: [[Float]] = [[Float]](repeating: [Float](repeating: 0, count: vocabSize), count: N)
        for (docIdx, docTF) in counts.tfCounts.enumerated() {
            for (fullIdx, count) in docTF {
                guard let col = reduced.fullIndexToColumn[fullIdx] else { continue }
                let tf = log(1 + Float(count))
                M[docIdx][col] = tf * idfWeights[col]
            }
        }

        // Determine effective rank: min(requestedRank, min(numDocs, K)).
        let effectiveRank = min(rank, min(N, vocabSize))

        // Run the deterministic Jacobi SVD on M (numDocs × vocabSize).
        // JacobiSVD requires m ≥ n (tall or square). If vocabSize > numDocs
        // the precondition would fail; guard by transposing if needed.
        // In practice, with a meaningful corpus, numDocs >> vocabSize is rare
        // for on-device estates; we handle both orientations.
        if N >= vocabSize {
            // Tall matrix: SVD on M directly (numDocs × vocabSize).
            do {
                svd = try JacobiSVD.decompose(
                    A: M, rank: effectiveRank, sweeps: min(svdSweeps, budget.maxSweeps),
                    shouldCancel: { budget.cancellationReason != nil })
            } catch {
                return .skipped(budget.cancellationReason ?? .cancelled)
            }
        } else {
            // Wide matrix: SVD on Mᵀ (vocabSize × numDocs), then swap U/Vt.
            var Mt: [[Float]] = [[Float]](repeating: [Float](repeating: 0, count: N), count: vocabSize)
            for i in 0..<N {
                for j in 0..<vocabSize {
                    Mt[j][i] = M[i][j]
                }
            }
            let transposedSVD: SVDResult
            do {
                transposedSVD = try JacobiSVD.decompose(
                    A: Mt, rank: effectiveRank, sweeps: min(svdSweeps, budget.maxSweeps),
                    shouldCancel: { budget.cancellationReason != nil })
            } catch {
                return .skipped(budget.cancellationReason ?? .cancelled)
            }
            // Swap: U becomes Vt, Vt becomes U (transposed).
            // For the wide case: M = V Σ Uᵀ where V is vocabSize × k,
            // U is numDocs × k. We want docVec = U[d] · Σ and queryVec
            // via folding. After swap, our "svd.U" is numDocs × k and
            // "svd.Vt" is k × vocabSize — same orientation as the tall case.
            let k = transposedSVD.rank
            // transposedSVD.U = vocabSize × k (left vectors of Mᵀ = right of M)
            // transposedSVD.Vt = k × numDocs (right vectors of Mᵀ = left rows of M)
            // For document embeddings we need U (numDocs × k) = transposedSVD.Vt transposed.
            let uNew: [[Float]] = (0..<N).map { d in
                (0..<k).map { r in transposedSVD.Vt[r][d] }
            }
            // Vt (k × vocabSize) = transposedSVD.U transposed.
            let vtNew: [[Float]] = (0..<k).map { r in
                (0..<vocabSize).map { j in transposedSVD.U[j][r] }
            }
            svd = SVDResult(U: uNew, singularValues: transposedSVD.singularValues, Vt: vtNew, rank: k)
        }
        return .completed
    }
}
