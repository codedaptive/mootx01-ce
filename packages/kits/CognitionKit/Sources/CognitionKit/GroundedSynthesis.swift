// GroundedSynthesis.swift
//
// A conscious recall recipe. It takes a recall frame, runs NeuronKit's hybrid
// recall (RRF + MMR over the GLK recall verb), drains the paged result, and
// synthesizes the full recalled set into a single `ContextDocument` for
// foundation-model consumption.
//
// No COW branch is touched, and there is no proposal or confirmation step.
// The recipe is pure conscious recall plus synthesis.
//
// Boundary discipline (spec B-1/B-2): the recipe holds no substrate state.
// The only substrate read is NeuronKit's `hybridRecall`, which reads through
// the single GLK `recall` verb boundary. `ContextSynthesizer.synthesize` is
// read-only (NeuronKit C-9): it consults only the rows already materialised
// in the page.
//
// Type resolution: `Drawer`, `RecallStream`, and `RecallFrame` are each
// declared in more than one kit in this dependency graph (LocusKit and the
// NeuronKit and GeniusLocusKit re-exports). Neither this file nor
// GroundedSynthesis+Run.swift spells `Drawer`. This file also imports LocusKit,
// only for the provenance gate, and qualifies `LocusKit.Sensitivity` there;
// GroundedSynthesis+Run.swift does not import LocusKit.
//   - `RecallFrameTuning`, `ContextDocument`, `ContextSynthesizer`, and
//     `hybridRecall` resolve to NeuronKit. This file does not spell `RecallStream`;
//     GroundedSynthesis+Run.swift does, and with no LocusKit import it gets NeuronKit's.
//   - `RecallFrame` resolves to GeniusLocusKit's typealias of
//     `LocusKit.RecallFrame`. `Input.frame` is that type, so a caller that
//     imports LocusKit may pass its own `LocusKit.RecallFrame`. It is the same type.

import Foundation
import GeniusLocusKit
import IntellectusLib
import LocusKit
import NeuronKit

/// Recall and ground a query into a synthesized context document.
public struct GroundedSynthesis: Recipe {

    /// Recipe input: the recall frame to ground, plus the hybrid-recall
    /// tuning (RRF/MMR/page-size). Tuning defaults to NeuronKit's spec
    /// defaults (k = 60, λ = 0.7, page 50).
    public struct Input: Sendable {
        /// The estate recall frame (filter chain, ordering, limit).
        public let frame: RecallFrame
        /// Caller-supplied timestamp, forwarded to `hybridRecall(now:)`, which
        /// stamps NeuronKit's recall telemetry with it. Required, with no
        /// default: this recipe never reads the clock itself.
        public let now: Date
        /// Hybrid-recall tuning knobs. Defaults to `.default`.
        public let tuning: RecallFrameTuning
        /// Cue terms for the lexical RRF lane. When non-empty, drawers are
        /// reranked by distinct-cue-term-match count before synthesis, so the
        /// most query-relevant drawers rise above the most recent. Default []
        /// keeps the input-order recency lane only. Forwarded to
        /// `hybridRecall(cueTerms:)`.
        public let cueTerms: [String]
        /// Maximum drawers fed into synthesis, applied after reranking, so the
        /// most cue-relevant drawers survive the cap. nil = no truncation. The
        /// cap bounds the synthesizer's work. The cue-pool bound keeps the
        /// ranking lane wide.
        public let cap: Int?
        /// Raw query text for the scored second lane (BM25 + vector through a
        /// GLK `.unionBest` request). This lane reaches relevant rows that share
        /// no cue terms with the question. nil = lexical-only grounding.
        public let query: String?
        /// Exclude rows gated by provenance sensitivity before synthesis.
        /// MCP read surfaces enable this because recall-frame sensitivity
        /// filters cover the adjective axis, not provenance bits 30...35.
        public let excludeProvenanceSensitive: Bool
        /// Scoring for the optional query lane. `.raw` is the default. Selected
        /// ARIA v2 requests use matrix-aware relevance, so recency cannot outrank
        /// an older exact match.
        public let scoredLaneScoring: GLKRecallScoring

        public init(
            frame: RecallFrame,
            now: Date,
            tuning: RecallFrameTuning = .default,
            cueTerms: [String] = [],
            cap: Int? = nil,
            query: String? = nil,
            excludeProvenanceSensitive: Bool = false,
            scoredLaneScoring: GLKRecallScoring = .raw
        ) {
            self.frame = frame
            self.now = now
            self.tuning = tuning
            self.cueTerms = cueTerms
            self.cap = cap
            self.query = query
            self.excludeProvenanceSensitive = excludeProvenanceSensitive
            self.scoredLaneScoring = scoredLaneScoring
        }
    }

    /// Bound on each grounding lane's pool. The cue predicate (lane A) and the
    /// scored search (lane B) already scope the pool, so this bound only guards
    /// pathological matches (200). The caller's `cap` bounds what feeds synthesis.
    public static let groundingPoolBound = 200

    /// Recipe output: the synthesized context document, the number of
    /// drawers it is grounded on, and the grounded pool's drawer IDs in
    /// rank order.
    public struct Output: Sendable {
        /// The synthesized, provenance-grounded context document. Never
        /// persisted (NeuronKit C-9) — handed to a foundation model.
        public let context: ContextDocument
        /// How many recalled drawers fed the synthesis.
        public let drawerCount: Int
        /// Drawer IDs of the ranked, capped, provenance-gated pool that fed
        /// the synthesis, in rank order (ARIA_MCP_SPEC § 8.7 (Grounded synthesis): the
        /// candidate section renders THIS pool — the two-lane ranking is a
        /// guarantee the presentation layer must not re-derive).
        public let rankedIDs: [String]

        public init(context: ContextDocument, drawerCount: Int, rankedIDs: [String]) {
            self.context = context
            self.drawerCount = drawerCount
            self.rankedIDs = rankedIDs
        }
    }

    public init() {}

    /// The hybrid recall `run` calls. It exists for tests (S-379), which set it
    /// through `@testable import` to run the recipe without an open estate;
    /// production never sets it, so it stays NeuronKit's `hybridRecall`.
    var hybridRecallHook: RecipeHooks.HybridRecall = RecipeHooks.productionHybridRecall

    public let name = "grounded_synthesis"
    public let version = "1.0.0"
    public let description =
        "Hybrid-recall a query and synthesize the recalled drawers into a single grounded context document."

    /// Sequences NeuronKit's `hybridRecall` and `ContextSynthesizer`.
    public let requiredCapabilities: [NeuronKitCapability] = [
        .hybridRecall, .synthesize,
    ]

    /// Admission decides from LocusKit's fail-closed decode of the whole
    /// provenance word: only normal and elevated are admitted. Undeclared or
    /// out-of-scale sensitivity decodes as secret and is refused.
    static func publicCaptureProvenance(_ provenance: Int64) -> Bool {
        [.normal, .elevated].contains(LocusKit.Sensitivity.failClosed(provenance: provenance))
    }
}
