import Foundation
import Testing
@testable import FactExtractionKitProviders

@Suite struct NuExtractQwenTokenizerParityTests {
    struct Case: Decodable, Sendable, CustomTestStringConvertible {
        let name: String
        let text: String
        let ids: [Int32]
        let decoded: String
        var testDescription: String { name }
    }
    struct Fixture: Decodable { let cases: [Case] }

    static let directory = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
        .deletingLastPathComponent().appendingPathComponent("Conformance")
    static let cases = try! JSONDecoder().decode(Fixture.self, from: Data(contentsOf:
        directory.appendingPathComponent("nuextract_qwen_parity_v1.json"))).cases
    static let mini = Result {
        try NuExtractQwenTokenizer(tokenizerJSON: directory.appendingPathComponent("nuextract_qwen_tokenizer_mini_v1.json"))
    }

    @Test(arguments: cases)
    func encodeMatchesRust(_ row: Case) throws {
        #expect(try Self.mini.get().encode(row.text) == row.ids)
    }

    @Test(arguments: cases)
    func decodeMatchesRust(_ row: Case) throws {
        #expect(try Self.mini.get().decode(row.ids) == row.decoded)
    }
}
