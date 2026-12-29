/// Greedy Tiny decoding with prefix reuse (contract 2.0.0 C5 v2).
///
/// The decoder remembers which token ids occupy the cache. A prompt that shares
/// a token prefix with them keeps those positions and feeds only the rest of
/// the prompt; `prefill` cannot start at an offset. When the steps have
/// `extend`, the rest goes in chunks of `extendLength` (the last one shorter);
/// otherwise it goes through `step`, one position at a time. Per-entry Tiny
/// prompts on one span share
/// `<|input|>\n### Text:\n{span}\n\n### Template:\n`, so the span is prefilled by
/// the first entry and read from the cache by the others.
///
/// A chunk always writes `extendLength` positions, so a chunk that would write
/// past the cache is not sent: from that point the rest goes through `step`.
/// The positions a short chunk pads are past the last real token. They are
/// never attended before they are overwritten: every later step at `p` admits
/// only positions `< p` (`tinyStepMask`) and writes `p` itself, and a later
/// chunk at `start` admits only positions `< start`, which `cached` vouches for.
///
/// Reuse is taken only when the kept prefix is longer than the part still to
/// feed, with or without `extend`. Through `step`, the rest is one model call
/// per token, so feeding most of a prompt that way costs more than one batched
/// prefill. Through `extend`, a rest longer than the prefix can take several
/// chunks, while the prefill is one call at its fixed shape (measured on the
/// 4-bit export, one chunk was only about 5% cheaper than that call). Every path feeds the same token ids at the same positions; `reusesPrefix:
/// false` always prefills. The paths compute the prompt's keys and values with
/// different kernels (one batched prefill, chunks, or per-token steps), so
/// equal outputs are measured, not guaranteed bit for bit: greedy decoding
/// could differ on a near-tie.
/// Comparing token ids, never strings, means a tokenizer that merges across the
/// prefix boundary only shortens the reuse.
///
/// It holds cache bookkeeping, reuse counts and generated tokens; the steps are passed to `generate`, so
/// an engine that owns a decoder and is its steps forms no reference cycle.
/// Not thread-safe: the caller serialises `generate`, as the Core AI execution
/// gate does for the engine, and always passes the same steps.
final class TinyGreedyDecoder {
    let reusesPrefix: Bool
    /// The token ids whose keys and values occupy cache positions `0..<cached.count`.
    private(set) var cached: [Int32] = []
    /// How many prompt tokens the last `generate` read from the cache instead of feeding.
    private(set) var lastReused = 0
    private(set) var lastExtendChunks = 0
    private(set) var lastGenerated: [Int32] = []

    init(reusesPrefix: Bool) {
        self.reusesPrefix = reusesPrefix
    }

    /// The number of leading prompt tokens to keep from the cache: the common
    /// prefix with `cached`, leaving at least one prompt token to feed (its
    /// logits pick the first output token), and zero unless it outweighs the rest.
    func reusableLength(_ prompt: [Int32]) -> Int {
        guard reusesPrefix else { return 0 }
        var common = 0
        while common < min(cached.count, prompt.count - 1), cached[common] == prompt[common] { common += 1 }
        return common > prompt.count - common ? common : 0
    }

    /// Greedy-decode after `prompt` for at most `maximumNewTokens` tokens.
    ///
    /// - Parameters:
    ///   - steps: the model functions whose cache `cached` describes.
    ///   - stopIDs: tokens that end generation; one before `complete` accepts is
    ///     an output that ended without completing.
    ///   - beforeEachToken: called before each prompt chunk fed by `extend`,
    ///     each prompt token fed by `step` and each output token (cancellation
    ///     and deadline checks).
    ///   - complete: the finished output for the tokens generated so far, or nil to continue.
    /// - Throws: `TinyDecoderExit` when the output stops, reaches the cache capacity or uses up
    ///   `maximumNewTokens` before it completes, and anything the steps or `beforeEachToken` throw.
    func generate(prompt: [Int32], steps: any TinyKeyValueSteps, maximumNewTokens: Int, stopIDs: Set<Int32>,
                  beforeEachToken: () throws -> Void, complete: ([Int32]) -> String?) async throws -> String {
        precondition(!prompt.isEmpty && prompt.count <= steps.capacity)
        lastGenerated = []
        var next = try await feedPrompt(prompt, steps, beforeEachToken)
        for _ in 0..<maximumNewTokens {
            try beforeEachToken()
            if stopIDs.contains(next) {
                throw TinyDecoderExit(kind: .stopToken(next), generated: lastGenerated.count)
            }
            guard cached.count < steps.capacity else {
                throw TinyDecoderExit(kind: .cacheCapacity, generated: lastGenerated.count)
            }
            lastGenerated.append(next)
            if let output = complete(lastGenerated) { return output }
            next = try await feed(next, at: cached.count, steps)
        }
        throw TinyDecoderExit(kind: .maximumNewTokens, generated: lastGenerated.count)
    }

    private func feedPrompt(_ prompt: [Int32], _ steps: any TinyKeyValueSteps,
                            _ beforeEachToken: () throws -> Void) async throws -> Int32 {
        let reuse = reusableLength(prompt)
        lastExtendChunks = 0
        var next: Int32
        if reuse > 0 {
            next = 0
            var position = reuse
            while position < prompt.count {
                try beforeEachToken()
                if let length = steps.extendLength, length > 0, position + length <= steps.capacity {
                    let end = min(position + length, prompt.count)
                    next = try await feed(Array(prompt[position..<end]), at: position, steps)
                    position = end
                } else {
                    next = try await feed(prompt[position], at: position, steps)
                    position += 1
                }
            }
        } else {
            cached = []
            next = try await steps.prefill(prompt)
            cached = prompt
        }
        lastReused = reuse
        return next
    }

    /// One `step`, keeping `cached` true even when it throws: the position it
    /// writes is forgotten first and recorded only once the step returns.
    private func feed(_ token: Int32, at position: Int, _ steps: any TinyKeyValueSteps) async throws -> Int32 {
        cached.removeSubrange(position...)
        let next = try await steps.step(token, at: position)
        cached.append(token)
        return next
    }

    /// One `extend` chunk at `start`, with the same bookkeeping as `feed`: only
    /// the chunk's real tokens are recorded, never the slots it pads.
    private func feed(_ tokens: [Int32], at start: Int, _ steps: any TinyKeyValueSteps) async throws -> Int32 {
        cached.removeSubrange(start...)
        let next = try await steps.extend(tokens, at: start)
        lastExtendChunks += 1
        cached.append(contentsOf: tokens)
        return next
    }
}
