// CorpusKitHostingTests fixtures: the helpers, fakes and fixtures its test files share.

import Foundation
import Testing
import CoreAI
import CorpusKit
import ModelRuntimeKit
@testable import CorpusKitProviders
import CorpusKitTestSupport

extension CorpusKitHostingTests {
    /// A span encoder whose runs the engine refuses.
    struct RefusingEncoder: SpanEncoder {
        var spec: EncoderModelSpec { .floor }
        func encodeQuery(_ text: String) async throws -> [Float] { throw EncoderError.engineRefused("refused on run (transient)") }
        func encodeSpans(_ spans: [String]) async throws -> [[Float]] { throw EncoderError.engineRefused("refused on run (transient)") }
    }

    struct MarkedEncoder: SpanEncoder {
        let deadReason: String?
        var spec: EncoderModelSpec { .floor }
        func encodeQuery(_ text: String) async throws -> [Float] { [] }
        func encodeSpans(_ spans: [String]) async throws -> [[Float]] { [] }
    }

    struct MarkedScorer: PairScorer {
        let deadReason: String?
        var profile: CrossEncoderProfile { .minilmL6 }
        var backend: String { "stand-in" }
        func score(query: String, spans: [String]) async throws -> [Float] { [] }
    }
}
