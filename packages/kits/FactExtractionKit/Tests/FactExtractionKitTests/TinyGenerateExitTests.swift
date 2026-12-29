#if os(macOS) && canImport(CoreAI)
import Testing
import FactExtractionKit
@testable import FactExtractionKitProviders

@Suite struct TinyGenerateExitTests {
    @Test(arguments: [
        ([Int32(24)], "output ended without a complete JSON object: exit stop token 24, 1 tokens generated, 2 scalars decoded"),
        ([], "output ended without a complete JSON object: exit maximum new tokens, 3 tokens generated, 6 scalars decoded"),
    ])
    func generateExit(_ row: (stops: [Int32], message: String)) async throws {
        let model = TinyPrefixReuseTests.StubModel(capacity: 16)
        let decoder = TinyGreedyDecoder(reusesPrefix: false)
        await #expect(throws: FactExtractionError.needsSubdivision(row.message)) {
            _ = try await tinyGenerate(encoded: [1, 2, 3], budget: nil, capacity: 16, prefillTokens: 3,
                maximumNewTokens: 3, stopIDs: Set(row.stops), decoder: decoder, steps: model,
                decode: { $0.map { _ in "e\u{301}" }.joined() })
        }
    }
}
#endif
