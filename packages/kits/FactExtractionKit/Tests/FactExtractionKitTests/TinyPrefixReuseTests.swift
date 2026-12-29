import Foundation
import Testing
import FactExtractionKit
@testable import FactExtractionKitProviders

/// Prefix reuse in the Swift Tiny runtime (contract 2.0.0 C5 v2): outputs are
/// identical with and without reuse. The stub model below makes every next
/// token a hash of the cache positions `tinyStepMask` opens plus the token
/// written, and never clears positions a later prompt does not write, so a
/// token fed at the wrong position, a skipped position, or a stale position
/// the mask leaves open would all change the output. With `extendLength` set it
/// also stands in for `extend_b`, writing a marker into the slots a short chunk
/// pads, so a padded slot read before it is overwritten changes the output too.
@Suite struct TinyPrefixReuseTests {
    /// A deterministic stand-in for `prefill_b`/`decode_b`, and `extend_b` when
    /// `extendLength` is set, over a cache of `capacity` positions.
    final class StubModel: TinyKeyValueSteps {
        let capacity: Int
        let extendLength: Int?
        private(set) var cache: [Int32?]
        private(set) var prefills = 0, steps = 0
        /// Every `extend` call: its start and its real token count.
        private(set) var extends: [(start: Int, count: Int)] = []
        /// Fail the step or the chunk at this position once, to leave the cache half written.
        var failAt: Int?
        init(capacity: Int, extendLength: Int? = nil) {
            self.capacity = capacity; self.extendLength = extendLength
            cache = Array(repeating: nil, count: capacity)
        }
        /// The positions a step at `position` reads: those the engine's mask opens, then the written one.
        private func next(through position: Int) -> Int32 {
            var hash: UInt64 = 1469598103934665603
            let mask = tinyStepMask(position: position, capacity: capacity)
            for index in 0..<capacity where mask[index] == 1 || index == position {
                hash = (hash ^ UInt64(UInt32(bitPattern: cache[index] ?? -1))) &* 1099511628211
            }
            return Int32(hash % 50)
        }
        /// Writes the prompt from position 0 and leaves every later position as it was.
        func prefill(_ tokens: [Int32]) async throws -> Int32 {
            prefills += 1
            for (position, token) in tokens.enumerated() { cache[position] = token }
            return next(through: tokens.count - 1)
        }
        func step(_ token: Int32, at position: Int) async throws -> Int32 {
            steps += 1
            if failAt == position { failAt = nil; cache[position] = -7; throw FactExtractionError.inferenceFailed("stub") }
            cache[position] = token
            return next(through: position)
        }
        /// As `extend_b`: writes the chunk from `start` and pads the rest of its E slots with a
        /// marker, so a padded slot that is ever read before it is overwritten changes the output.
        func extend(_ tokens: [Int32], at start: Int) async throws -> Int32 {
            let length = try #require(extendLength)
            // The bounds `extend_b` relies on: writing past the cache would be out of range.
            #expect(!tokens.isEmpty && tokens.count <= length && start + length <= capacity)
            extends.append((start, tokens.count))
            let inputs = tinyExtendInputs(tokens: tokens, start: start, length: length, capacity: capacity)
            for offset in 0..<length {
                cache[start + offset] = offset < tokens.count ? inputs.inputIDs[offset] : -9
            }
            if failAt == start { failAt = nil; throw FactExtractionError.inferenceFailed("stub") }
            return next(through: Int(inputs.start + inputs.position))
        }
    }

    /// Per-entry prompts: three spans, four templates each; a span is a long run
    /// of tokens, a template a short one, so the shared prefix outweighs the rest.
    static let prompts: [[Int32]] = (0..<3).flatMap { span in (0..<4).map { prompt(span: span, template: $0) } }
    static func prompt(span: Int, template: Int) -> [Int32] {
        let text: [Int32] = (0..<40).map { Int32(100 + span * 50 + $0 % 37) }
        let schema: [Int32] = (0..<(6 + template)).map { Int32(60 + template * 3 + $0) }
        return [1, 2] + text + [3] + schema + [4]
    }

    /// `outputLength` generated tokens complete an output.
    static func run(reusesPrefix: Bool, model: StubModel, prompts: [[Int32]] = prompts,
                    outputLength: Int = 8) async throws -> ([String], TinyGreedyDecoder) {
        let decoder = TinyGreedyDecoder(reusesPrefix: reusesPrefix)
        var outputs: [String] = []
        for prompt in prompts {
            outputs.append(try await decoder.generate(prompt: prompt, steps: model, maximumNewTokens: 12, stopIDs: [49],
                beforeEachToken: {}, complete: { $0.count == outputLength ? $0.map(String.init).joined(separator: " ") : nil }))
        }
        return (outputs, decoder)
    }

    @Test("Outputs are identical with and without prefix reuse, and reuse skips the span")
    func outputsAreIdenticalWithAndWithoutReuse() async throws {
        let full = StubModel(capacity: 256), reused = StubModel(capacity: 256)
        let (withoutReuse, _) = try await Self.run(reusesPrefix: false, model: full)
        let (withReuse, _) = try await Self.run(reusesPrefix: true, model: reused)
        #expect(withReuse == withoutReuse)
        #expect(full.prefills == 12)
        // One prefill per span; every other entry continues from the span's cache.
        #expect(reused.prefills == 3)
    }

    @Test("A reused rest shorter than E is one extend_b chunk at the kept prefix, outputs unchanged")
    func aShortRestIsOneExtendChunk() async throws {
        let reference = try await Self.run(reusesPrefix: false, model: StubModel(capacity: 256)).0
        let model = StubModel(capacity: 256, extendLength: 16)
        let (outputs, _) = try await Self.run(reusesPrefix: true, model: model)
        #expect(outputs == reference)
        #expect(model.prefills == 3)
        // Within each span, entries 1-3 continue after the 43-token span prefix with the rest of their prompt.
        let expected = (0..<3).flatMap { _ in (1..<4).map { (start: 43, count: Self.prompt(span: 0, template: $0).count - 43) } }
        #expect(model.extends.map(\.start) == expected.map(\.start))
        #expect(model.extends.map(\.count) == expected.map(\.count))
        // Only the generated tokens go through decode_b.
        let decodeOnly = StubModel(capacity: 256)
        _ = try await Self.run(reusesPrefix: true, model: decodeOnly)
        #expect(model.steps == decodeOnly.steps - expected.reduce(0) { $0 + $1.count })
    }

    @Test("A rest of exactly E is one full chunk and a longer rest goes E tokens at a time")
    func restsOfExactlyAndMoreThanE() async throws {
        let prompts = [Self.prompts[0], Self.prompts[1], Self.prompts[2]]
        let reference = try await Self.run(reusesPrefix: false, model: StubModel(capacity: 256), prompts: prompts).0
        // Entry 1's rest is 8 tokens (7 schema tokens and the closing one), entry 2's is 9.
        let model = StubModel(capacity: 256, extendLength: 8)
        let (outputs, decoder) = try await Self.run(reusesPrefix: true, model: model, prompts: prompts)
        #expect(outputs == reference)
        #expect(model.extends.map(\.start) == [43, 43, 51])
        #expect(model.extends.map(\.count) == [8, 8, 1])
        #expect(decoder.lastExtendChunks == 2)
    }

    @Test("Without extend_b the rest goes through decode_b one token at a time")
    func withoutExtendTheRestGoesThroughSteps() async throws {
        let model = StubModel(capacity: 256)
        let (_, decoder) = try await Self.run(reusesPrefix: true, model: model, prompts: [Self.prompts[0], Self.prompts[1]])
        #expect(model.extendLength == nil && model.extends.isEmpty)
        #expect(decoder.lastReused == 43)
        #expect(decoder.lastExtendChunks == 0)
        // The 8 rest tokens and the generated tokens, all steps.
        let fresh = StubModel(capacity: 256)
        _ = try await Self.run(reusesPrefix: true, model: fresh, prompts: [Self.prompts[0]])
        #expect(model.steps - fresh.steps == 8 + 7)
    }

    @Test("A chunk that would write past the cache is never sent; the rest goes through decode_b")
    func aChunkPastTheCacheGoesThroughSteps() async throws {
        let prompts = [Self.prompts[0], Self.prompts[1]]
        let reference = try await Self.run(reusesPrefix: false, model: StubModel(capacity: 64), prompts: prompts).0
        // 43 + 32 > 64: no chunk fits, so every rest token is a step.
        let model = StubModel(capacity: 64, extendLength: 32)
        let (outputs, _) = try await Self.run(reusesPrefix: true, model: model, prompts: prompts)
        #expect(outputs == reference)
        #expect(model.extends.isEmpty)
        // 43 + 16 <= 64: the chunk fits, so the rest of 8 is one chunk.
        let fits = StubModel(capacity: 64, extendLength: 16)
        #expect(try await Self.run(reusesPrefix: true, model: fits, prompts: prompts).0 == reference)
        #expect(fits.extends.map(\.start) == [43])
    }

    @Test("A chunk ending exactly at the cache's end is sent; once a later chunk would pass it, the rest goes through decode_b")
    func theCacheEndIsCheckedOnEveryChunk() async throws {
        // A 60-token prompt after the 43-token span: a rest of 17, two chunks of E = 10 (at 43 and 53).
        let prompts = [Self.prompts[0], Self.prompt(span: 0, template: 10)]
        // One output token, so generation needs only the prompt's positions.
        func reference(_ capacity: Int) async throws -> [String] {
            try await Self.run(reusesPrefix: false, model: StubModel(capacity: capacity), prompts: prompts, outputLength: 1).0
        }
        // 53 + 10 == 63: the second chunk ends at the cache's last position and is sent.
        let exact = StubModel(capacity: 63, extendLength: 10)
        #expect(try await Self.run(reusesPrefix: true, model: exact, prompts: prompts, outputLength: 1).0 == reference(63))
        #expect(exact.extends.map(\.start) == [43, 53])
        #expect(exact.extends.map(\.count) == [10, 7])
        // 53 + 10 > 62: the first chunk fits and is sent, the second does not, so its 7 tokens are steps (the
        // first prompt prefills, and one output token needs no step).
        let past = StubModel(capacity: 62, extendLength: 10)
        #expect(try await Self.run(reusesPrefix: true, model: past, prompts: prompts, outputLength: 1).0 == reference(62))
        #expect(past.extends.map(\.start) == [43])
        #expect(past.steps == 7)
    }

    @Test("A failed extend_b chunk leaves the cache bookkeeping at its start, and the next call is still identical")
    func aFailedChunkDoesNotPoisonTheCache() async throws {
        let reference = try await Self.run(reusesPrefix: false, model: StubModel(capacity: 256)).0
        let model = StubModel(capacity: 256, extendLength: 16)
        let decoder = TinyGreedyDecoder(reusesPrefix: true)
        func generate(_ prompt: [Int32]) async throws -> String {
            try await decoder.generate(prompt: prompt, steps: model, maximumNewTokens: 12, stopIDs: [49],
                beforeEachToken: {}, complete: { $0.count == 8 ? $0.map(String.init).joined(separator: " ") : nil })
        }
        #expect(try await generate(Self.prompts[0]) == reference[0])
        model.failAt = 43
        await #expect(throws: FactExtractionError.self) { _ = try await generate(Self.prompts[1]) }
        #expect(decoder.cached.count == 43)
        #expect(try await generate(Self.prompts[1]) == reference[1])
        #expect(try await generate(Self.prompts[2]) == reference[2])
        _ = try await generate(Self.prompts[4])
        #expect(decoder.lastExtendChunks == 0)
    }

    @Test("extend_b inputs: ids right-padded to E, the cache mask admits positions before start, position is the last real token")
    func extendInputs() {
        let inputs = tinyExtendInputs(tokens: [5, 6, 7], start: 4, length: 6, capacity: 12)
        #expect(inputs.inputIDs == [5, 6, 7, 0, 0, 0])
        #expect(inputs.mask == [1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0])
        #expect(inputs.start == 4)
        #expect(inputs.position == 2)
        // A chunk of exactly E that ends at the cache's last position.
        let full = tinyExtendInputs(tokens: [1, 2], start: 10, length: 2, capacity: 12)
        #expect(full.inputIDs == [1, 2] && full.position == 1 && full.mask.filter { $0 == 1 }.count == 10)
    }

    @Test("A step mask opens exactly the positions before the step")
    func stepMaskOpensThePositionsBeforeTheStep() {
        #expect(tinyStepMask(position: 0, capacity: 4) == [0, 0, 0, 0])
        #expect(tinyStepMask(position: 2, capacity: 4) == [1, 1, 0, 0])
        #expect(tinyStepMask(position: 4, capacity: 4) == [1, 1, 1, 1])
    }

    @Test("Cancellation and the deadline are checked before each reused prompt token is fed")
    func reusedPromptTokensAreFedOnlyAfterTheCheck() async throws {
        let model = StubModel(capacity: 256)
        let decoder = TinyGreedyDecoder(reusesPrefix: true)
        func generate(_ prompt: [Int32], check: () throws -> Void) async throws -> String {
            try await decoder.generate(prompt: prompt, steps: model, maximumNewTokens: 12, stopIDs: [],
                beforeEachToken: check, complete: { $0.count == 8 ? "done" : nil })
        }
        _ = try await generate(Self.prompts[0]) {}
        let steps = model.steps, cached = decoder.cached
        #expect(decoder.reusableLength(Self.prompts[1]) > 0)
        await #expect(throws: CancellationError.self) { _ = try await generate(Self.prompts[1]) { throw CancellationError() } }
        #expect(model.steps == steps)
        #expect(decoder.cached == cached)
    }

    @Test("Reuse keeps the common token prefix only when it outweighs the rest, and leaves one token to feed")
    func reusableLengthRule() async throws {
        let model = StubModel(capacity: 256)
        let (_, decoder) = try await Self.run(reusesPrefix: true, model: model, prompts: [Self.prompts[0]])
        let span = Array(Self.prompts[0].prefix(43))
        #expect(decoder.reusableLength(Self.prompts[1]) >= span.count)
        // A prompt identical to what the cache holds still feeds its last token.
        #expect(decoder.reusableLength(Self.prompts[0]) == Self.prompts[0].count - 1)
        // Another span shares only the first two tokens: not worth stepping through the rest.
        #expect(decoder.reusableLength(Self.prompts[4]) == 0)
        #expect(TinyGreedyDecoder(reusesPrefix: false).reusableLength(Self.prompts[0]) == 0)
    }

    @Test("A step that fails mid-prompt leaves the cache bookkeeping true, and the next call is still identical")
    func aFailedStepDoesNotPoisonTheCache() async throws {
        let reference = try await Self.run(reusesPrefix: false, model: StubModel(capacity: 256)).0
        let model = StubModel(capacity: 256)
        let decoder = TinyGreedyDecoder(reusesPrefix: true)
        func generate(_ prompt: [Int32]) async throws -> String {
            try await decoder.generate(prompt: prompt, steps: model, maximumNewTokens: 12, stopIDs: [49],
                beforeEachToken: {}, complete: { $0.count == 8 ? $0.map(String.init).joined(separator: " ") : nil })
        }
        #expect(try await generate(Self.prompts[0]) == reference[0])
        // The second entry fails while feeding its schema tokens: that position is forgotten.
        model.failAt = 45
        await #expect(throws: FactExtractionError.self) { _ = try await generate(Self.prompts[1]) }
        #expect(decoder.cached.count == 45)
        #expect(try await generate(Self.prompts[1]) == reference[1])
        #expect(try await generate(Self.prompts[2]) == reference[2])
    }
}
