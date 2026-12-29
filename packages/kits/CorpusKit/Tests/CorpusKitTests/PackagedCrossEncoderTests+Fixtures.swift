// PackagedCrossEncoderTests fixtures: the helpers, fakes and fixtures its test files share.

import Testing
import Foundation
@testable import CorpusKit
@testable import CorpusKitProviders
import CorpusKitTestSupport

extension PackagedCrossEncoderTests {
    /// `SynapseKit/Tests/Fixtures/encoder/cross_encoder_reference_logits.json`.
    struct CrossEncoderReferenceLogits: Decodable {
        struct Pair: Decodable {
            let query: String
            let span: String
            let tokens: Int
            let logit: Float
        }
        let tolerance: Float
        let pairs: [Pair]
    }

    func loadCrossEncoderReferenceLogits() throws -> CrossEncoderReferenceLogits {
        let url = tokenizerParityFixtureURL()
            .deletingLastPathComponent()
            .appendingPathComponent("cross_encoder_reference_logits.json")
        return try JSONDecoder().decode(CrossEncoderReferenceLogits.self, from: Data(contentsOf: url))
    }
}
