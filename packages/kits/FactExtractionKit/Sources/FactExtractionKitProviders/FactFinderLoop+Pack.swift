extension FactFinderLoop {
    /// One target per shrink result, sorted stably by kind (code points),
    /// start and end; a target merges into the block before it when it has
    /// the same kind and starts at or before that block's end.
    public static func blocks(words: [FactFinderLoopWord], shrinks: [FactFinderLoopShrink]) -> [FactFinderLoopBlock] {
        let targets = shrinks.enumerated().map { order, shrink in
            (order, FactFinderLoopBlock(kind: shrink.kind, start: words[shrink.result.lo].start,
                                        end: words[shrink.result.hi - 1].end, lo: shrink.result.lo, hi: shrink.result.hi, targets: 1))
        }.sorted { a, b in
            guard a.1.kind.utf8.elementsEqual(b.1.kind.utf8) else { return a.1.kind.utf8.lexicographicallyPrecedes(b.1.kind.utf8) }
            return (a.1.start, a.1.end, a.0) < (b.1.start, b.1.end, b.0)
        }
        var blocks: [FactFinderLoopBlock] = []
        for (_, target) in targets {
            guard let last = blocks.last, last.kind.utf8.elementsEqual(target.kind.utf8), target.start <= last.end else {
                blocks.append(target)
                continue
            }
            blocks[blocks.count - 1] = FactFinderLoopBlock(kind: last.kind, start: last.start, end: max(last.end, target.end),
                                                           lo: min(last.lo, target.lo), hi: max(last.hi, target.hi), targets: last.targets + 1)
        }
        return blocks
    }

    /// Next-fit packing of `blocks` in order, one kind per payload. A kind
    /// change closes the open payload; so does a block whose addition would
    /// flag it (input tokens over `payloadBudget`, targets over `maxTargets`).
    /// A block flagged on its own is emitted alone at once. Nothing is dropped.
    public static func pack(text: String, blocks: [FactFinderLoopBlock], parameters: FactFinderLoopParameters,
                            inputTokens: (String, String) throws -> Int) throws -> [FactFinderLoopPayload] {
        let scalars = Array(text.unicodeScalars)
        var payloads: [FactFinderLoopPayload] = [], pending: (blocks: [FactFinderLoopBlock], payload: FactFinderLoopPayload)?
        for block in blocks {
            if let current = pending, !current.blocks[0].kind.utf8.elementsEqual(block.kind.utf8) {
                payloads.append(current.payload)
                pending = nil
            }
            var trial = try payload((pending?.blocks ?? []) + [block], scalars: scalars, parameters: parameters, inputTokens: inputTokens)
            if let current = pending, trial.flagged {
                payloads.append(current.payload)
                pending = nil
                trial = try payload([block], scalars: scalars, parameters: parameters, inputTokens: inputTokens)
            }
            if trial.flagged {
                payloads.append(trial)
                continue
            }
            pending = ((pending?.blocks ?? []) + [block], trial)
        }
        if let current = pending { payloads.append(current.payload) }
        return payloads
    }

    /// The payload of `group`, blocks of one kind: its texts joined, the
    /// rendered prompt's count, the target sum and the two flags.
    private static func payload(_ group: [FactFinderLoopBlock], scalars: [Unicode.Scalar], parameters: FactFinderLoopParameters,
                                inputTokens: (String, String) throws -> Int) throws -> FactFinderLoopPayload {
        let kind = group[0].kind
        let text = group.map { slice(scalars, $0.start, $0.end) }.joined(separator: joiner)
        let tokens = try inputTokens(kind, text)
        let targets = group.reduce(0) { $0 + $1.targets }
        return FactFinderLoopPayload(kind: kind, pieces: group.map { FactFinderLoopWindow(lo: $0.lo, hi: $0.hi) }, text: text,
                                     inputTokens: tokens, targets: targets,
                                     oversize: tokens > parameters.payloadBudget, overTargets: targets > parameters.maxTargets)
    }
}
