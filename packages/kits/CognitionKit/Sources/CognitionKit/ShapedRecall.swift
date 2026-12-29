// ShapedRecall.swift
//
// A SINGLE parameterized recall recipe driven by a named RecallShape preset.
// One recipe covers every preset, so no recipe type is needed per shape.
// ShapedRecall takes a preset NAME, resolves it to the GLK `RecallShape`
// signed-weight vector via `RecallShape.preset(_:)`, and runs the estate recall
// verb through GLK in `.unionBest` / `.matrixAware` with that shape applied. The
// preset steers WHICH lanes vote and how hard (forward / exclude / suppress /
// invert) and how deep the candidate frontier runs. The engine math is
// unchanged: a preset is a weight vector over the existing fusion, never new
// substrate math.
//
// Boundary discipline (spec B-1/B-2): the recipe holds no substrate state and
// owns no math. Its substrate touches are GLK recall verbs, plus NeuronKit's
// hybridRecall on the session_hybrid route. It sequences: resolve a name to a
// shape, run one recall, project the hits.
//
// The four ARIA filtering adjectives compose ORTHOGONALLY with the preset: the
// preset RANKS (it shapes the fusion), the adjective FILTERS (it constrains the
// candidate set via the LocusKit filter chain). ShapedRecall takes the filter as
// a separate Input field and never folds it into the shape, keeping the two
// concerns independent.
//
// Determinism: a preset resolves to a pure value. The recipe never reads the
// clock. `Input.now` is caller-supplied. On the preset path it is the instant
// the GLK recall runs at (`recall(_:_:now:)`); on the session_hybrid path
// NeuronKit `hybridRecall(now:)` stamps its recall telemetry with it.
// `runAssisted`'s balanced preset recall is the preset path, so it recalls at
// `now` too. The explicit-signal path (`kit.querySignal`) and `runAssisted`'s
// `querySignal` reads cannot consume it: the Swift GLK `querySignal` takes no
// caller clock. No ranking step reads it.
//
// Type resolution: `Drawer` and `RecallFrame` are declared in more than one kit
// in this dependency graph. This file imports GeniusLocusKit, which re-exports
// the LocusKit value types it names, and LocusKit for the `Filter` and
// `RecallFrame` that Input carries.

import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit

/// Recall a query with a named RecallShape preset or one explicit stored signal.
///
/// One recipe, every shape: the `preset` name selects the steering vector from
/// the GLK roster (`RecallShape.presetNames`). `"balanced"`, and any unknown
/// name, runs unsteered.
public struct ShapedRecall: Recipe {

    public init() {}

    /// The hybrid recall the session_hybrid path calls. It exists for tests
    /// (S-379), which set it through `@testable import` to run that path
    /// without an open estate; production never sets it, so it stays
    /// NeuronKit's `hybridRecall`.
    var hybridRecallHook: RecipeHooks.HybridRecall = RecipeHooks.productionHybridRecall

    public let name = "shaped_recall"
    public let version = "1.0.0"
    public let description =
        "Recall a query with a named signed-weight RecallShape preset applied — forward, exclude, suppress, or invert individual fusion lanes (and bound the candidate frontier) by selecting one of the roster presets, instead of the uniform balanced fusion."

    /// Declared empty. The session_hybrid route also calls NeuronKit's
    /// hybridRecall, which this list does not declare (SPEC § 10.1, K-3).
    public let requiredCapabilities: [NeuronKitCapability] = []

    public func run(
        input: Input,
        estate: EstateHandle,
        kit: GeniusLocusKit
    ) async throws -> Output {
        try await run(input: input, estate: estate, reads: kit, kit: kit)
    }

    /// Runs shaped recall with its estate reads taken from `reads`; the public
    /// entry passes the GeniusLocusKit actor as both. Only the session_hybrid
    /// path uses `kit`, which it hands to `hybridRecallHook`.
    func run(
        input: Input,
        estate: EstateHandle,
        reads: some RecipeEstateReads,
        kit: GeniusLocusKit
    ) async throws -> Output {
        // session_hybrid: a special-case route through NeuronKit's hybridRecall
        // scoredLane seam, then SessionHybridFusion post-processing.
        //
        // hybridRecall is the only path session_hybrid uses. It enforces the
        // RECENCY-SHALL-NOT-DOMINATE invariant and the scoring-evidence gate: only
        // BM25, Hamming, and dense-bearing hits form the relevance lead block.
        // SessionHybridFusion then applies temporal-window and speaker-aware boosts
        // as a secondary sort key over that output. A boost can lift a hit past hits
        // ranked up to about 35 places above it (see SessionHybridFusion), so the
        // boost path does not preserve the evidence gate by construction.
        // hybridRecall takes the GeniusLocusKit actor, so this route also takes `kit`.
        guard input.signal == nil, input.preset == "session_hybrid" else {
            return try await runReading(input: input, estate: estate, reads: reads)
        }
        // Spec B-5: verify capabilities before any substrate touch.
        try verifyCapabilities(required: requiredCapabilities)
        let appliedPreset = RecallShape.presetNames.contains(input.preset)
            ? input.preset
            : "balanced"
        return try await runSessionHybrid(input: input, estate: estate, reads: reads, kit: kit,
                                          appliedPreset: appliedPreset)
    }
}
