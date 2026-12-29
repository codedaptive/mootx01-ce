// NeuronKit+ReductionScore.swift
//
// The per-candidate scorer over `NeuronKit.ReductionSignal` (ReductionSignals.swift).

import Foundation
import GeniusLocusKit
import LatticeLib
import LocusKit
import SubstrateML

extension NeuronKit {
    // MARK: - Per-candidate scorers

    /// Score `candidate` under `signal` against `query`, in [0, 1]. For the
    /// set-level `mmr` and `assembly` signals this returns 0.5 (the neutral
    /// coarse-order-preserving value; the composition fold handles both).
    ///
    /// - Parameters:
    ///   - signal: which signal component to evaluate.
    ///   - query: the query context (text + optional lattice anchor).
    ///   - candidate: the candidate carrying its dense signal + content.
    /// - Returns: a deterministic score in [0, 1].
    public static func reductionScore(
        _ signal: ReductionSignal,
        query: ReductionQuery,
        candidate: ReductionCandidate
    ) -> Double {
        switch signal {
        case .text:
            // Coarse content-word match + distinctive bonus, in [0, 1].
            return Double(queryPrecision(query: query.text, candidate: candidate.content))
        case .hamming:
            return hammingSimilarity(candidate.score.hammingDistance)
        case .matrix:
            // Co-occurrence is already a [0, 1] lane contribution; clamp for safety.
            return clamp01(Double(candidate.score.coOccurrence))
        case .lattice:
            return latticeAnchorSimilarity(
                queryUDC: query.udcCode, queryQID: query.qid,
                candidateUDC: candidate.udcCode, candidateQID: candidate.qid)
        case .bm25:
            // BM25 is an unbounded positive score; squash monotonically into
            // [0, 1) with x/(1+x) so larger raw scores rank higher without a
            // corpus-dependent normalization constant.
            return squash(Double(candidate.score.bm25))
        case .vector:
            // The vector lane is already the normalized [0, 1] similarity.
            return clamp01(Double(candidate.score.vector))
        case .dense:
            // The dense float lane is already the normalized [0, 1] cosine
            // similarity ((cosine + 1) / 2) carried from GLK. Clamp for safety.
            return clamp01(Double(candidate.score.dense))
        case .tokenExact:
            return tokenExactRate(query: query.text, candidate: candidate.content)
        case .temporalState:
            // Body-free structural currency: a currently-believed record (state
            // Cluster A) scores 1.0; a superseded/terminal one scores 0.0. The
            // dense, dream-independent currency signal. eventTime recency is a
            // relative (pool-wide) comparison and so is not a per-candidate
            // term; the state cluster is the per-candidate structural marker.
            return candidate.isCurrentlyBelieved ? 1.0 : 0.0
        case .temporalText:
            // Content currency markers: reward an explicit "current" marker,
            // penalize a "superseded" marker.
            return temporalTextScore(candidate.content)
        case .mmr, .assembly:
            // Set-level; not a per-candidate score. The composition fold handles
            // the diversity re-rank (`mmr`) and the split-fact expansion
            // (`assembly`). Returning the neutral 0.5 keeps a misuse harmless and
            // leaves the coarse order undisturbed when one of these is the only
            // term in a composition.
            return 0.5
        }
    }
}
