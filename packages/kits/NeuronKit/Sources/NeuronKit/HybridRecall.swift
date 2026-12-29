// HybridRecall.swift
//
// NeuronKit's hybrid-recall wrapper over the GLK estate `recall` verb.
// Per NEURONKIT_SPEC B-6, hybrid recall combines a BM25 lexical path
// and a vector semantic path, fuses them with Reciprocal Rank Fusion
// (k = 60), reranks with Maximal Marginal Relevance (λ = 0.7 by
// default), and pages the reranked output into an `AsyncSequence`.
//
// MOOTx01 invariant B-1: NeuronKit never calls LocusKit, SynapseKit, or
// CorpusKit directly. The estate handle is the only substrate boundary
// available. The estate's `recall` verb today returns a single
// `[Drawer]` array — its underlying RecallStream is drained inside the
// GLK boundary before the rows reach this wrapper. Consequently this
// wrapper cannot see the separate BM25 and vector ranked lists, so the
// true RRF fusion described in the spec is bounded by what the verb
// returns. The wrapper therefore:
//
//   1. Treats the verb's ordered `[Drawer]` as L₁ (the single fused
//      list the boundary chose to surface), and constructs a degenerate
//      L₂ that equals L₁. RRF over (L₁, L₁) collapses to the same
//      ordering as L₁ but the implementation runs the math
//      identically — so the day the estate surface widens to expose
//      separate lexical and semantic lists, only the fan-in changes.
//   2. Runs MMR diversity reranking over the fused list with
//      λ = `tuning.mmrLambda` (default 0.7), computing similarity
//      between drawers from the textual content shingles (a
//      deterministic, vector-free proxy — actual embedding similarity
//      lives behind the verb and is not reachable from here under B-1).
//      C-8 demands MMR reranking on *every* page; this wrapper applies
//      it once over the full result before paging, which guarantees
//      every emitted page is from the reranked sequence.
//   3. Pages the reranked drawers into a NeuronKit-owned
//      `RecallStream` `AsyncSequence`, where each `Page` carries
//      `rows`, `pageIndex`, `isLast`, and its rows' span hits (see
//      `Page.spanHit(for:)`). The page size comes from
//      `tuning.pageSize`, defaulting to 50 (matches LocusKit's default
//      so callers see a consistent page granularity end-to-end).
//
// The `RecallStream` and `RecallStream.Page` types declared here are
// deliberately distinct from `LocusKit.RecallStream` and its
// `RecallPage` (different layer, different module). Wherever both are
// in scope they must be fully qualified.

import Foundation
import GeniusLocusKit
import IntellectusLib
import LocusKit
import SubstrateML

/// Hybrid recall over the estate addressed by `handle`. Wraps the
/// GLK `recall` verb (the only legal substrate boundary per B-1),
/// applies RRF + MMR per spec B-6, and pages the result into a
/// NeuronKit `RecallStream` `AsyncSequence`.
///
/// `tuning` controls the recall fusion and reranking parameters
/// independently of `RecallFrame`'s filter chain; the defaults match
/// the spec (k = 60, λ = 0.7). Pass a non-default `tuning` to override
/// the provisioned and spec recall-tuning values on a per-call basis.
///
/// - Parameter frame: The estate recall frame (filter chain, ordering,
///   limit). Passed unchanged through `glk.recall`.
/// - Parameter handle: Estate handle. The single legal substrate
///   entry point.
/// - Parameter glk: The GeniusLocusKit actor that owns the estate.
/// - Parameter now: Caller-supplied timestamp for recall telemetry and
///   the instant passed to each GLK recall lane it runs.
/// - Parameter tuning: RRF/MMR/page-size tuning. Defaults per spec.
/// - Parameter cueTerms: Distinctive terms for the lexical rerank lane.
/// - Parameter scoredLane: Optional scored second lane (see `ScoredLane`).
///   nil preserves the single-lane behavior exactly.
/// - Returns: A `RecallStream` over the MMR-reranked drawer set; each page
///   also carries the scored lane's span hits for its rows
///   (`RecallStream.Page.spanHit(for:)`).
/// - Throws: `GeniusLocusKitError.estateNotOpen` if the handle is
///   stale, raised by the provisioned recall-tuning read, the
///   `chest_recall_diversity` preference read, or `recall`; or any verb
///   error raised by the boundary.
public func hybridRecall(
    _ frame: RecallFrame,
    handle: EstateHandle,
    on glk: GeniusLocusKit,
    now: Date,
    tuning: RecallFrameTuning = .default,
    cueTerms: [String] = [],
    scoredLane: ScoredLane? = nil
) async throws -> RecallStream {
    try await hybridRecall(
        frame,
        source: .estate(glk: glk, handle: handle, now: now),
        now: now,
        tuning: tuning,
        cueTerms: cueTerms,
        scoredLane: scoredLane)
}
