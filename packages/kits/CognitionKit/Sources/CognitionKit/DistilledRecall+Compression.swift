import Foundation
import ContextDistillLib
import GeniusLocusKit
import LocusKit
import NeuronKit
import SubstrateML

extension DistilledRecall {

    /// Runs distilled recall through the supplied reads; the public entries
    /// pass the GeniusLocusKit actor.
    func run(
        input: Input,
        estate: EstateHandle,
        reads: some RecipeEstateReads,
        scorer: (any TokenScorer)?
    ) async throws -> Output {
        // Exact-search request shape (`moot_memory_search`): unionBest mode,
        // matrixAware fusion, full hydration. The selector changes payloads only,
        // never matching or ranking.
        let request = GLKRecallRequest(
            frame: RecallFrame(
                filterChain: [input.filter],
                hydrationLevel: .full,
                limit: input.limit),
            mode: .unionBest,
            scoring: .matrixAware,
            limit: input.limit,
            fallback: .allowDegraded,
            queryText: input.query,
            // origin: .internal — B-10a: recipe layer is never external;
            // only the ARIA_MCP boundary passes .external.
            origin: .internal,
            // Door label carried by the trace rows and the signal log file name.
            door: "recall_distilled",
            // Sub-span scoring is off. It is an additive-cost stage this recipe does not request.
            subSpanScoring: .off
        )
        let result = try await reads.recall(estate, request, now: input.now)

        // Compress each hit at read time. ContextDistillLib does the compression.
        // Each match carries token estimates for its distilled text and for its
        // full content. The ARIA surface sums both over the rows it emits.
        var matches: [DistilledMatch] = []
        var compressionResults: [CompressionResult] = []
        for hit in result.hits {
            guard let drawer = hit.drawer else { continue }
            // Both paths use whole-document v23 for the fallback text.
            let fallbackResult = ContextDistiller(referenceExpansionLimits: input.referenceExpansionLimits).distill(
                DistillationInput(original: drawer.content), converter: .intentSpanV23Attributed,
                boundedSelection: true)
            let fallbackText = fallbackResult.selectionDetails["compression_skipped"] as? Bool == true
                ? drawer.content : fallbackResult.aiText
            // Deterministic recall requires no tokenizer or model provider.
            if input.compressionStrategy == .deterministic {
                let base = fallbackText
                matches.append(DistilledMatch(id: drawer.id, text: base,
                    tokenCount: GeniusLocusKit.estimatedTokenCount(of: base),
                    originalTokenCount: GeniusLocusKit.estimatedTokenCount(of: drawer.content),
                    score: Double(hit.score.final), parentNodeId: drawer.parentNodeId,
                    spanHit: RoomNameResolution.spanHit(of: hit)))
                continue
            }
            let block = AttributedEvidenceBlock(sourceID: drawer.id, sourceRevision: drawer.id,
                text: drawer.content, originalSpans: [.init(startScalar: 0,
                    endScalar: drawer.content.unicodeScalars.count, startUTF8Byte: 0,
                    endUTF8Byte: drawer.content.utf8.count)], attribution: drawer.sourceFile ?? drawer.id,
                protectedSpans: [])
            // Budget uses the same tokenizer as the selection pipeline (`countBudgetTokens`),
            // not a whitespace estimate. With no exact count and no targetTokens, the budget is 1.
            let exactBudget = try? await scorer?.countBudgetTokens(fallbackText)
            let budget = max(1, input.targetTokens ?? exactBudget ?? 1)
            let receipt = await LearnedEvidenceCompressor.compress(.init(blocks: [block],
                strategy: input.compressionStrategy, targetTokens: budget,
                tokenizerBudgetID: "cl100k_base", workLimit: input.compressionWorkLimit,
                preservationPolicy: input.preservationPolicy), scorer: scorer,
                now: input.now,
                deterministic: { original in
                    AttributedEvidenceBlock(sourceID: original.sourceID,
                        sourceRevision: original.sourceRevision, text: fallbackText,
                        attribution: original.attribution)
                })
            if input.compressionStrategy == .learnedRequired && receipt.status == .unavailable {
                throw DistilledRecallCompressionError.learnedProviderUnavailable(receipt.reason ?? "unavailable")
            }
            compressionResults.append(receipt)
            let text = receipt.blocks.first?.text ?? drawer.content
            matches.append(DistilledMatch(
                id: drawer.id,
                text: text,
                tokenCount: GeniusLocusKit.estimatedTokenCount(of: text),
                originalTokenCount: GeniusLocusKit.estimatedTokenCount(of: drawer.content),
                score: Double(hit.score.final),
                parentNodeId: drawer.parentNodeId,
                spanHit: RoomNameResolution.spanHit(of: hit)))
        }

        return Output(
            matches: matches,
            discrimination: classifyDistilledDiscrimination(matches.map { $0.score }),
            compressionResults: compressionResults)
    }
}

// MARK: - Discrimination classifier

/// Classify how well the search scores separate the top match from the rest.
///
/// Thresholds match AriaMcpKit.RecallDiscrimination:
///   HIGH_MARGIN = 0.25: topGap at which rank-1 is clearly the best match.
///   LOW_MARGIN  = 0.05: topGap below which rank-1 is indistinguishable from rank-2.
///   LOW_SPREAD  = 0.15: spread below which the entire list is effectively flat.
///   EPS         = 1e-9: prevents division by zero on all-zero score vectors.
private func classifyDistilledDiscrimination(_ scores: [Double]) -> DistilledDiscriminationLevel {
    guard scores.count >= 2 else { return .single }
    let s0 = scores[0]
    let s1 = scores[1]
    let sLast = scores[scores.count - 1]
    let denom = max(abs(s0), 1e-9)
    let topGap = (s0 - s1) / denom
    let spread = (s0 - sLast) / denom
    if topGap >= 0.25 { return .high }
    if topGap < 0.05 && spread < 0.15 { return .low }
    return .medium
}
