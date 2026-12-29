// FDCMatcher+ScoreMode.swift
//
// How `FDCMatcher` turns an overlap into a score (FDCMatcher.swift).

import Foundation

extension FDCMatcher {
    /// How the per-code overlap is turned into a score. The score function
    /// is applied CONSISTENTLY to both the Step-4 argmax and the Step-5
    /// descent overlap, so the descent target is always scored on the same
    /// footing as the argmax winner. The direct-construction default is
    /// `.raw`; the FDC bundle (FDC+Bundle.swift) opts in to `.idf` (the shipped
    /// runtime mode).
    ///
    /// Over the membership signatures (a code's term SET) and the runtime bag
    /// (term -> count `n`), with overlap `O = bag ∩ sig`:
    ///   - `.raw`:       Σ_{t∈O} bag[t].                 (direct-init default)
    ///   - `.idf`:       Σ_{t∈O} bag[t]·idf(t).
    ///   - `.cosine`:    (Σ_{t∈O} bag[t]) / sqrt(|sig|).
    ///   - `.idfCosine`: (Σ_{t∈O} bag[t]·idf(t)) / sqrt(Σ_{t∈sig} idf(t)²).
    /// where idf(t) = ln(N / df(t)), N = total code signatures, df(t) = number
    /// of signatures containing t. The bag-side norm is constant across codes
    /// for a fixed query, so it is dropped from both `.cosine` and `.idfCosine`
    /// (it cannot change any argmax or descent comparison); the signature-side
    /// norm — what actually penalizes big signatures — is kept.
    public enum ScoreMode: Sendable {
        case raw, idf, cosine, idfCosine
    }
}
