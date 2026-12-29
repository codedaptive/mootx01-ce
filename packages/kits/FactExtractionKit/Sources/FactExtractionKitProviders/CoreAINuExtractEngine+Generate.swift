import FactExtractionKit
import Foundation

#if os(macOS) && canImport(CoreAI)
extension CoreAINuExtractEngine {
    var capacity: Int { cacheLength }

    var extendLength: Int? { extendTokens }

    /// How many prompt tokens the last `generate` read from the cache.
    var lastReusedTokens: Int { decoder.lastReused }

    var lastExtendChunks: Int { decoder.lastExtendChunks }

    func generate(_ prompt: String, budget: FactWorkBudget? = nil) async throws -> String {
        try await tinyGenerate(encoded: tokenizer.encode(prompt), budget: budget, capacity: cacheLength,
            prefillTokens: prefillTokens, maximumNewTokens: maximumNewTokens, stopIDs: stopIDs,
            decoder: decoder, steps: self, decode: tokenizer.decode)
    }
}
#endif
