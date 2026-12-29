#if os(macOS) && canImport(CoreAI)
import Testing
@testable import FactExtractionKitProviders

@Suite struct TinyPrefillInputsTests {
    static let rows: [([Int32], Int, [Int32], [Int32], Int32)] = [
        ([7, 8, 9], 5, [7, 8, 9, 0, 0], [1, 1, 1, 0, 0], 2),
        ([4, 5], 2, [4, 5], [1, 1], 1),
        ([151_643], 3, [151_643, 0, 0], [1, 0, 0], 0),
    ]

    @Test(arguments: rows)
    func tinyPrefillInputsPadsToTheFixedShape(row: ([Int32], Int, [Int32], [Int32], Int32)) {
        let result = tinyPrefillInputs(tokens: row.0, length: row.1)
        #expect(result.inputIDs == row.2)
        #expect(result.mask == row.3)
        #expect(result.position == row.4)
    }
}
#endif
