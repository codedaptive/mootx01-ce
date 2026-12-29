// CorpusScoreSubSpansTests fixtures: the helpers, fakes and fixtures its test files share.

import CorpusKitTestSupport
import Foundation
import Testing
import PersistenceKit
@testable import PersistenceKitSQLite
@testable import CorpusKit
import CorpusKitProviders
import SynapseKit
import EngramLib

extension CorpusScoreSubSpansTests {
    struct CorpusDirectionalProvider: EmbeddingProvider, Sendable {
        let modelID = "test-corpus-directional-v1"
        let modelVersion = "1.0.0"

        func embed(_ text: String) async throws -> Engram { .zero }

        func embedFloat(_ text: String) async throws -> [Float] {
            try await SubSpanRangesTests.DirectionalFloatProvider().embedFloat(text)
        }
    }
}
