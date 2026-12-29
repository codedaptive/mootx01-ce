import Foundation
import Testing
@testable import ModelRuntimeKitProviders

struct LLMLinguaBudgetTokenizerTests {
    @Test(.enabled(if: ProcessInfo.processInfo.environment["MOOT_TEST_CL100K_RANKS"] != nil, "Set MOOT_TEST_CL100K_RANKS to canonical cl100k_base.tiktoken"))
    func testUpstreamCountsAndReservedTokens() throws {
        let path = try #require(ProcessInfo.processInfo.environment["MOOT_TEST_CL100K_RANKS"])
        let tokenizer = try LLMLinguaBudgetTokenizer(ranksURL: URL(fileURLWithPath: path))
        let fixtures = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
            .deletingLastPathComponent().appendingPathComponent("Fixtures/cl100k-counts.json")
        let rows = try JSONSerialization.jsonObject(with: Data(contentsOf: fixtures)) as! [[String: Any]]
        for row in rows {
            #expect(try tokenizer.count(row["text"] as! String) == row["count"] as! Int)
        }
        #expect(throws: (any Error).self) { try tokenizer.count("<|endoftext|>") }
    }
}
