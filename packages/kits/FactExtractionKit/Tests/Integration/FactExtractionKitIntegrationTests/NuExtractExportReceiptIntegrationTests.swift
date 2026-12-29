#if os(macOS) && canImport(CoreAI)
@testable import FactExtractionKitProviders
import FactExtractionKit
import Foundation
import Testing

struct NuExtractExportReceiptIntegrationTests {
    @Test("The Core AI Tiny engine runs at the receipt's fixed shape and refuses a longer prompt",
          .enabled(if: ProcessInfo.processInfo.environment["MOOTX01_TINY_COREAI_ASSET"] != nil
                       && ProcessInfo.processInfo.environment["MOOTX01_TINY_TOKENIZER"] != nil))
    func coreAIEngineAtTheFixedShape() async throws {
        let environment = ProcessInfo.processInfo.environment
        let asset = URL(fileURLWithPath: environment["MOOTX01_TINY_COREAI_ASSET"]!, isDirectory: true)
        let receipt = try NuExtractExportReceipt(beside: asset)
        let engine = try await CoreAINuExtractEngine(assetURL: asset,
            tokenizerURL: URL(fileURLWithPath: environment["MOOTX01_TINY_TOKENIZER"]!), maximumNewTokens: 1024,
            prefillTokens: receipt.prefillTokens)
        if let prompts = environment["MOOTX01_TINY_PROMPTS"] {
            for line in try String(contentsOfFile: prompts, encoding: .utf8).split(separator: "\n") {
                let entry = try #require(try JSONSerialization.jsonObject(with: Data(line.utf8)) as? [String: Any])
                do { print("live-entry ok \(try await engine.generate(try #require(entry["prompt"] as? String)))") }
                catch {
                    print("live-entry error \(error)")
                    #expect(error as? FactExtractionError != .needsSubdivision("prompt exceeds the fixed prefill shape"))
                }
            }
        }
        let long = String(repeating: "Maya Lopez works as a nurse in Lisbon. ", count: engine.prefillTokens / 6)
        let codec = try NuExtractQwenTokenizer(tokenizerJSON: URL(fileURLWithPath: environment["MOOTX01_TINY_TOKENIZER"]!))
        #expect(codec.encode(long).count > engine.prefillTokens)
        await #expect(throws: FactExtractionError.needsSubdivision("prompt exceeds the fixed prefill shape")) {
            _ = try await engine.generate(long)
        }
    }
}
#endif
