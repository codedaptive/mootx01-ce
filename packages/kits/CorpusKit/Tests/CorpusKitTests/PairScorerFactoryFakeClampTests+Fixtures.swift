// PairScorerFactoryFakeClampTests fixtures: the helpers, fakes and fixtures its test files share.

import Testing
import Foundation
@testable import CorpusKit
@testable import CorpusKitProviders
import CorpusKitTestSupport

extension PairScorerFactoryFakeClampTests {
    /// A fake `PairInference` that reports a fixed sequence length. Instantiated
    /// with the tokenizer the factory chose after applying the clamp, so the test
    /// can verify the clamped `maxTokens` without loading a real model.
    final class FakePairInferenceForClamp: PairInference, @unchecked Sendable {
        /// Advertised compiled sequence length — triggers the factory clamp when
        /// this value is below the profile's `maxSequence`.
        let fixedLength: Int? = 128
        var backend: String { "fake-clamp" }
        /// The tokenizer the factory passed to the seam.
        let tokenizer: WordPieceTokenizer
        init(tokenizer: WordPieceTokenizer) { self.tokenizer = tokenizer }
        func logits(query: String, spans: [String]) async throws -> [Float] {
            spans.map { _ in 0.0 }
        }
    }
}
