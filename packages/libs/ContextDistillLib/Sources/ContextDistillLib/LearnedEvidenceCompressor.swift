// Query-time learned evidence compression.
// Over the line limit: compress is one function whose nested helpers share its state; it is kept whole.

import Foundation

/// Query-time evidence compression. Its fallback is injected by the consumer
/// so the frozen deterministic distiller remains authoritative and unchanged.
public enum LearnedEvidenceCompressor {
    /// Time allowed for scoring, added to the caller's `now` for every score request.
    public static let scorerDeadlineAllowance: TimeInterval = 30

    /// Compresses evidence with scorer deadlines derived from the supplied `now`.
    /// The consumer's deterministic callback remains the fallback when learning is unavailable.
    public static func compress(_ request: CompressionRequest, scorer: (any TokenScorer)?, now: Date,
                                deterministic: @Sendable (AttributedEvidenceBlock) -> AttributedEvidenceBlock)
        async -> CompressionResult {
        let original = request.blocks
        func tokenCount(_ blocks: [AttributedEvidenceBlock]) async -> (value: Int, exact: Bool) {
            var total = 0, allExact = true
            for block in blocks {
                let exact = try? await scorer?.countBudgetTokens(block.text)
                allExact = allExact && exact != nil
                total += exact ?? Self.units(block.text).count
            }
            return (total, allExact)
        }
        func receipt(_ blocks: [AttributedEvidenceBlock], _ applied: CompressionStrategy,
                     _ status: CompressionStatus, _ reason: String?, _ provider: String? = nil) async -> CompressionResult {
            let count = await tokenCount(blocks)
            return .init(blocks: blocks,
                retainedOriginalSpans: blocks.reduce(into: [:]) { $0[$1.sourceID, default: []] += $1.originalSpans },
                requestedTokens: request.targetTokens,
                actualTokens: count.value,
                tokenizerBudgetID: !count.exact && request.tokenizerBudgetID == "cl100k_base" ? "whitespace-estimate" : request.tokenizerBudgetID,
                strategyApplied: applied, providerIdentity: provider, status: status, reason: reason)
        }
        func complete(_ reason: String) async -> CompressionResult {
            await receipt(original, .deterministic, .compressionSkipped, reason)
        }
        func fallback(_ reason: String) async -> CompressionResult {
            if request.strategy == .learnedRequired { return await receipt(original, .learnedRequired, .unavailable, reason) }
            if request.strategy != .deterministic && request.preservationPolicy == .completeSourceOnFailure { return await complete(reason) }
            let blocks = original.map(deterministic)
            let count = await tokenCount(blocks)
            return await receipt(blocks, .deterministic,
                count.value > request.targetTokens ? .budgetUnmet : .compressed, reason)
        }
        guard request.targetTokens > 0, request.workLimit > 0,
              !request.tokenizerBudgetID.isEmpty, original.count <= 32,
              original.allSatisfy({ !$0.sourceID.isEmpty && !$0.sourceRevision.isEmpty }) else {
            return await fallback("invalid or exhausted compression budget")
        }
        if request.strategy == .deterministic { return await fallback("deterministic base selected") }
        guard let scorer else { return await fallback("learned provider unavailable") }
        var originalTokens = 0
        do {
            for block in original {
                let exact = try await scorer.countBudgetTokens(block.text)
                originalTokens += exact ?? Self.units(block.text).count
            }
        } catch { return await fallback("budget tokenizer unavailable: \(error)") }
        if request.retentionRate == nil && originalTokens <= request.targetTokens { return await receipt(original, request.strategy, .unchanged, nil) }
        do {
            var scored: [(block: AttributedEvidenceBlock, units: [Unit], keep: Set<Int>, labels: [[Int]])] = []
            var candidates: [(block: Int, unit: Int, score: Double)] = []
            var provider: String?
            var remainingWork = request.workLimit
            var nativeBlocks: [AttributedEvidenceBlock] = []
            let rate = request.retentionRate ?? min(1, Double(request.targetTokens) / Double(max(1, originalTokens)))
            guard rate.isFinite && rate > 0 && rate <= 1 else { return await fallback("invalid retention rate") }
            for (blockIndex, block) in original.enumerated() {
                let words = Self.units(block.text)
                guard words.count <= remainingWork else { return await fallback("token-score work bound exceeded") }
                remainingWork -= words.count
                let nativeRequest = TokenScoreRequest(blockID: block.sourceID, text: block.text,
                    protectedSpans: block.protectedSpans, deadline: now.addingTimeInterval(Self.scorerDeadlineAllowance))
                if let native = try await scorer.scoreLLMLingua(nativeRequest) {
                    guard scored.isEmpty, provider == nil || provider == native.packageID else {
                        return await fallback("mixed compression recipes")
                    }
                    provider = native.packageID
                    let projection = try LLMLinguaSelection.project(native, source: block.text, rate: rate)
                    nativeBlocks.append(.init(sourceID: block.sourceID, sourceRevision: block.sourceRevision,
                        text: projection.text, originalSpans: projection.spans, attribution: block.attribution,
                        protectedSpans: block.protectedSpans))
                    continue
                }
                guard nativeBlocks.isEmpty else { return await fallback("mixed compression recipes") }
                let output = try await scorer.score(.init(blockID: block.sourceID,
                    text: block.text, protectedSpans: block.protectedSpans,
                    deadline: now.addingTimeInterval(Self.scorerDeadlineAllowance)))
                guard !output.truncated, !output.packageID.isEmpty,
                      !output.tokenizerID.isEmpty, !output.recipeID.isEmpty,
                      Self.valid(output, for: block.text),
                      provider == nil || provider == output.packageID else {
                    return await fallback("invalid token-score coverage or provider identity")
                }
                provider = output.packageID
                var keep = Set<Int>()
                for (index, word) in words.enumerated() {
                    guard let score = output.scores.filter({ Self.overlaps($0.span, word.span) })
                        .map(\.keepScore).max() else {
                        return await fallback("uncovered source word")
                    }
                    if block.protectedSpans.contains(where: { Self.overlaps($0, word.span) })
                        || Self.protects(word.text, first: index == 0) {
                        keep.insert(index)
                    } else { candidates.append((blockIndex, index, score)) }
                }
                var labels = [[Int]](repeating: [], count: words.count)
                for turn in speakerTurns(Array(block.text.unicodeScalars)) {
                    let labelWords = words.indices.filter {
                        words[$0].span.startScalar >= turn.start && words[$0].span.startScalar < turn.bodyStart
                    }
                    for index in words.indices where words[index].span.startScalar >= turn.start
                        && words[index].span.startScalar < turn.end {
                        labels[index] = labelWords
                    }
                }
                // Protected labels outrank budget; candidate labels must fit (SPEC: Optional learned recall compression).
                let initiallyKept = keep
                for index in initiallyKept { keep.formUnion(labels[index]) }
                scored.append((block, words, keep, labels))
            }
            if nativeBlocks.count == original.count {
                let exceedsBudget = await tokenCount(nativeBlocks).value > request.targetTokens
                return await receipt(nativeBlocks, request.strategy, exceedsBudget ? .budgetUnmet : .compressed,
                    exceedsBudget ? "Microsoft percentile selection exceeds requested token budget" : nil, provider)
            }
            func renderedCost(_ keep: Set<Int>) -> Int {
                let indices = keep.sorted()
                return indices.count + zip(indices, indices.dropFirst()).filter { $1 > $0 + 1 }.count
            }
            for candidate in candidates.sorted(by: { $0.score == $1.score
                ? ($0.block, $0.unit) < ($1.block, $1.unit) : $0.score > $1.score }) {
                let before = scored[candidate.block].keep
                scored[candidate.block].keep.insert(candidate.unit)
                let labels = scored[candidate.block].labels[candidate.unit]
                scored[candidate.block].keep.formUnion(labels)
                if scored.reduce(0, { $0 + renderedCost($1.keep) }) > request.targetTokens {
                    scored[candidate.block].keep = before
                }
            }
            let budgetUnmet = scored.reduce(0, { $0 + renderedCost($1.keep) }) > request.targetTokens
            let blocks = scored.map { item -> AttributedEvidenceBlock in
                let sourceBytes = Array(item.block.text.utf8)
                var rendered = ""; var spans: [EvidenceSpan] = []; var previous: Int? = nil
                for index in item.keep.sorted() {
                    let word = item.units[index]
                    if let previous {
                        let gap = sourceBytes[item.units[previous].span.endUTF8Byte..<word.span.startUTF8Byte]
                        // Preserve adjacent source gaps; omitted words use a line ellipsis only when the gap contains LF.
                        if index == previous + 1 {
                            rendered += String(decoding: gap, as: UTF8.self)
                        } else {
                            rendered += gap.contains(0x0A) ? "\n…\n" : " … "
                        }
                    }
                    rendered += word.text; spans.append(word.span); previous = index
                }
                return .init(sourceID: item.block.sourceID, sourceRevision: item.block.sourceRevision,
                    text: rendered, originalSpans: spans, attribution: item.block.attribution,
                    protectedSpans: item.block.protectedSpans)
            }
            return await receipt(blocks, request.strategy, budgetUnmet ? .budgetUnmet : .compressed,
                budgetUnmet ? "protected content exceeds requested budget" : nil, provider)
        } catch { return await fallback("learned provider failed: \(error)") }
    }
}
