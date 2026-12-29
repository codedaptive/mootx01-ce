// ReductionComposition.swift
//
// A REDUCTION COMPOSITION is a declarative recipe: an ordered, weighted list of
// signal components folded into one precision score per candidate, then a
// BOUNDED top-k re-rank. It is the data-driven unit the optimizer enumerates —
// adding a composition is a registry entry, not a new type.
//
// The bounded-reduce discipline (the matrixAware over-prune lesson): a
// composition only RE-ORDERS the coarse pool and truncates to the caller's
// `limit`; it never prunes the pool below the coarse grab. The true target,
// once surfaced by the coarse grab, can never be dropped out of the returned
// set — found@10 holds while found@1/MRR lift.
//
// Determinism: the fold is a pure function of (query, candidates). The final
// sort is stable by construction — precision score descending, then candidate
// content ascending (tie-break on content string for determinism across runs),
// then coarse-pool rank ascending (last resort for identical-content pairs) —
// so the reduce is bit-reproducible.

import Foundation

extension NeuronKit {

    /// A named, declarative reduction composition: a weighted sum of signal
    /// components plus the bounded-reduce policy. Pure and deterministic.
    public struct ReductionComposition: Sendable, Equatable, Codable {
        /// The composition's stable name — the gauntlet column id and the
        /// `composition` arg value on `moot_recall_precise`.
        public let name: String
        /// The weighted signal terms summed into the per-candidate precision
        /// score. Set-level signals (`mmr`, `assembly`) are applied after the
        /// weighted-sum sort: `mmr` as a diversity re-rank, `assembly` as a
        /// split-fact partner expansion, both in declaration order.
        public let terms: [WeightedSignal]
        /// The MMR trade-off λ for the `mmr` re-rank term, in [0, 1]. 1.0 is
        /// pure relevance (no diversity); lower values trade relevance for
        /// diversity. Ignored when no `mmr` term is present.
        public let mmrLambda: Double

        /// Build a composition. `mmrLambda` defaults to 0.7 (the HybridRecall
        /// default) and is used only when a term names `mmr`.
        public init(name: String, terms: [WeightedSignal], mmrLambda: Double = 0.7) {
            self.name = name
            self.terms = terms
            self.mmrLambda = mmrLambda
        }

        /// The per-candidate terms (everything except the set-level `mmr`).
        var perCandidateTerms: [WeightedSignal] { terms.filter { !$0.signal.isSetLevel } }

        /// True when this composition includes an `mmr` diversity re-rank pass.
        var hasMMR: Bool { terms.contains { $0.signal == .mmr } }

        /// True when this composition includes the `assembly` split-fact
        /// expansion pass.
        var hasAssembly: Bool { terms.contains { $0.signal == .assembly } }

        /// The per-candidate terms that read NO content (the dense signals):
        /// the narrow-then-hydrate reduce scores these over the wide pool
        /// body-free, before any hydration.
        var densePerCandidateTerms: [WeightedSignal] {
            perCandidateTerms.filter { !$0.signal.needsContent }
        }

        /// The per-candidate terms that read content (`text`, `tokenExact`):
        /// evaluated only after the survivors are hydrated.
        var contentPerCandidateTerms: [WeightedSignal] {
            perCandidateTerms.filter { $0.signal.needsContent }
        }

        /// True when this composition needs a hydrated body for ANY term — a
        /// content per-candidate term or the content-shingle `mmr` re-rank.
        /// When false, the narrow-then-hydrate reduce never hydrates at all.
        var needsContent: Bool { terms.contains { $0.signal.needsContent } }
    }
}
