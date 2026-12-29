import Testing
import FactExtractionKit
@testable import FactExtractionKitProviders

@Suite struct TinyDecoderExitTests {
    @Test(arguments: [
        (64, true, 8, nil as TinyDecoderExit.Kind?, 0, 0),
        (4, false, 8, .some(.cacheCapacity), 1, 1),
        (64, false, 3, .some(.maximumNewTokens), 3, 3),
    ])
    func generateExit(_ row: (capacity: Int, stop: Bool, maximum: Int, kind: TinyDecoderExit.Kind?, generated: Int, steps: Int)) async throws {
        let first = try await TinyPrefixReuseTests.StubModel(capacity: 64).prefill([1, 2, 3])
        let model = TinyPrefixReuseTests.StubModel(capacity: row.capacity)
        let decoder = TinyGreedyDecoder(reusesPrefix: false)
        let expected = TinyDecoderExit(kind: row.kind ?? .stopToken(first), generated: row.generated)
        await #expect(throws: expected) {
            _ = try await decoder.generate(prompt: [1, 2, 3], steps: model, maximumNewTokens: row.maximum,
                stopIDs: row.stop ? [first] : [], beforeEachToken: {}, complete: { _ in row.stop ? "complete" : nil })
        }
        #expect(model.steps == row.steps)
        #expect(decoder.lastGenerated.count == row.generated)
    }

    @Test(arguments: [
        (TinyDecoderExit.Kind.stopToken(7), 0, 0, "output ended without a complete JSON object: exit stop token 7, 0 tokens generated, 0 scalars decoded"),
        (.cacheCapacity, 1, 5, "output ended without a complete JSON object: exit cache capacity, 1 tokens generated, 5 scalars decoded"),
        (.maximumNewTokens, 3, 12, "output ended without a complete JSON object: exit maximum new tokens, 3 tokens generated, 12 scalars decoded"),
    ])
    func refusal(_ row: (kind: TinyDecoderExit.Kind, generated: Int, scalars: Int, message: String)) {
        let exit = TinyDecoderExit(kind: row.kind, generated: row.generated)
        #expect(exit.refusal(scalars: row.scalars) == FactExtractionError.needsSubdivision(row.message))
    }
}
