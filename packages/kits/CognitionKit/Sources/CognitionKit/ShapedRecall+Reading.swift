import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit

extension ShapedRecall {
    /// Runs the explicit-signal path or the preset path through the supplied
    /// reads. `run(input:estate:reads:kit:)` routes session_hybrid to
    /// `runSessionHybrid` before it reaches here, because that route needs the
    /// GeniusLocusKit actor.
    func runReading(
        input: Input,
        estate: EstateHandle,
        reads: some RecipeEstateReads
    ) async throws -> Output {
        precondition(input.signal != nil || input.preset != "session_hybrid",
                     "session_hybrid runs through run(input:estate:reads:kit:)")
        // Spec B-5: verify capabilities before any substrate touch.
        try verifyCapabilities(required: requiredCapabilities)

        if let signal = input.signal {
            let result = try await reads.querySignal(estate, SignalReadRequest(
                query: input.query, signal: signal, mode: input.mode ?? "",
                filter: input.filter, limit: input.limit, budget: input.frontierK))
            // The items' rooms are raw parent node ids; the projected matches
            // carry the display names. `selectedSignalResult` keeps the raw ids.
            let nodeNames = try await RoomNameResolution.resolve(
                kit: reads, handle: estate,
                parentNodeIds: result.resultKind == "sources" ? result.items.map(\.room) : [])
            let matches = RoomNameResolution.signalMatches(result, nodeNames: nodeNames)
            return Output(matches: matches, appliedPreset: "",
                          selectedSignalResult: result, readReceipt: result.readReceipt)
        }

        // Resolve the preset name to its shape. "balanced" and unknown names
        // resolve to no shape, so the recall runs unsteered. The applied-preset
        // echo reports "balanced" in that case.
        let appliedPreset = RecallShape.presetNames.contains(input.preset)
            ? input.preset
            : "balanced"

        let shape = RecallShape.preset(input.preset)

        // Run the recall through GLK in `.unionBest` with `.matrixAware` scoring.
        // This mode activates the full weighted column set (locus, bm25, hamming,
        // dense, fieldFit, coOccurrence, temporal, graph, preference) that the preset
        // roster steers. Full hydration gives each hit its body. The shape passes
        // through unchanged. A nil shape fuses uniformly.
        let request = Self.balancedRequest(
            query: input.query, filter: input.filter, limit: input.limit,
            shape: shape, frontierK: input.frontierK,
            fallback: .allowDegraded)
        let result = try await reads.recall(estate, request, now: input.now)

        // Each hit becomes a PreciseMatch, in the fused rank order. score.final
        // is the fused score the shape produced, reported as the precision. The
        // room is the parent node's display name, "" when unknown.
        let nodeNames = try await RoomNameResolution.resolve(
            kit: reads, handle: estate, parentNodeIds: result.hits.map { $0.drawer?.parentNodeId })
        let matches = RoomNameResolution.preciseMatches(hits: result.hits, nodeNames: nodeNames)

        return Output(matches: matches, appliedPreset: appliedPreset)
    }

    /// The shared balanced unionBest request. Transcript recall builds on it to
    /// add its strict directive without duplicating the first-stage policy.
    static func balancedRequest(
        query: String,
        filter: LocusKit.Filter,
        limit: Int,
        shape: RecallShape? = nil,
        frontierK: Int? = nil,
        fallback: RecallFallbackPolicy
    ) -> GLKRecallRequest {
        let frame = LocusKit.RecallFrame(
            filterChain: [filter], hydrationLevel: .full, limit: limit,
            ordering: .byEventTimeDesc)
        return GLKRecallRequest(
            frame: frame, mode: .unionBest, scoring: .matrixAware, limit: limit,
            fallback: fallback, queryText: query, origin: .internal,
            // The door this request serves names its trace rows and its
            // developer signal log file.
            recallShape: shape, door: "recall_shaped", frontierK: frontierK, subSpanScoring: .off,
            rerankDirective: nil)
    }

    /// The transcript-only balanced request. Construction lives here so
    /// CognitionKit selects the strict lower-layer policy without importing the
    /// CorpusKit implementation type.
    static func balancedTranscriptRequest(
        query: String,
        filter: LocusKit.Filter
    ) -> GLKRecallRequest {
        let frame = LocusKit.RecallFrame(
            filterChain: [filter], hydrationLevel: .full, limit: 50,
            ordering: .byEventTimeDesc)
        return GLKRecallRequest(
            frame: frame, mode: .unionBest, scoring: .matrixAware, limit: 50,
            fallback: .allowDegraded, queryText: query, origin: .internal,
            recallShape: nil, door: "memory_recall_transcript", frontierK: nil, subSpanScoring: .off,
            rerankDirective: .strictTranscript())
    }
}
