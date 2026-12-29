import CryptoKit
import Foundation
import Testing
@testable import FactExtractionKitProviders

@Suite struct NuExtractQwenTokenizerFullFileIntegrationTests {
    struct Case: Decodable {
        let name: String
        let text: String
        let ids: [Int32]
        let decoded: String
    }
    struct Fixture: Decodable { let cases: [Case] }

    static let directory = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
        .deletingLastPathComponent().deletingLastPathComponent().appendingPathComponent("Conformance")
    static let cases = try! JSONDecoder().decode(Fixture.self, from: Data(contentsOf:
        directory.appendingPathComponent("nuextract_qwen_parity_v1.json"))).cases
    static let environment = ProcessInfo.processInfo.environment

    @Test(.enabled(if: environment["MOOTX01_NUEXTRACT_TOKENIZER"] != nil))
    func fullFileEncodeMatchesRust() throws {
        let path = try #require(Self.environment["MOOTX01_NUEXTRACT_TOKENIZER"])
        let tokenizer = try NuExtractQwenTokenizer(tokenizerJSON: URL(fileURLWithPath: path))
        for row in Self.cases {
            #expect(tokenizer.encode(row.text) == row.ids, "\(row.name)")
            #expect(tokenizer.decode(row.ids) == row.decoded, "\(row.name)")
        }
    }

    @Test(.enabled(if: environment["MOOTX01_NUEXTRACT_TOKENIZER"] != nil &&
                   environment["MOOTX01_NUEXTRACT_PARITY_PROMPT"] != nil))
    func fullFilePromptProbe() throws {
        let path = try #require(Self.environment["MOOTX01_NUEXTRACT_TOKENIZER"])
        let promptPath = try #require(Self.environment["MOOTX01_NUEXTRACT_PARITY_PROMPT"])
        let tokenizer = try NuExtractQwenTokenizer(tokenizerJSON: URL(fileURLWithPath: path))
        let ids = tokenizer.encode(try String(contentsOfFile: promptPath, encoding: .utf8))
        let bytes = ids.flatMap { id in
            let value = UInt32(bitPattern: id).littleEndian
            return withUnsafeBytes(of: value) { Array($0) }
        }
        func digest(_ bytes: some DataProtocol) -> String {
            SHA256.hash(data: bytes).map { String(format: "%02x", $0) }.joined()
        }
        print("PARITY_PROBE swift count \(ids.count)")
        for (index, start) in stride(from: 0, to: bytes.count, by: 128).enumerated() {
            print("PARITY_PROBE swift chunk \(index) \(digest(Data(bytes[start..<min(start + 128, bytes.count)])))")
        }
        let whole = digest(Data(bytes))
        print("PARITY_PROBE swift whole \(whole)")
        if let expected = Self.environment["MOOTX01_NUEXTRACT_PARITY_EXPECT"] {
            #expect("\(ids.count):\(whole)" == expected)
        }
    }
}
