// SubSpanBudgetTests fixtures: the helpers, fakes and fixtures its test files share.

import CorpusKitTestSupport
import Foundation
import Testing
import PersistenceKit
@testable import PersistenceKitSQLite
@testable import CorpusKit
import CorpusKitProviders
import SynapseKit
import EngramLib

extension SubSpanBudgetTests {
    /// Routes like `FirstTokenRoutingProvider` and counts every `embedFloat` call,
    /// the inference-call meter the budget bounds.
    final class CountingRoutingProvider: EmbeddingProvider, @unchecked Sendable {
        let modelID = "test-counting-routing-v1"
        let modelVersion = "1.0.0"
        private let lock = NSLock()
        private var _calls = 0
        var calls: Int { lock.withLock { _calls } }

        func embed(_ text: String) async throws -> Engram {
            throw SynapseKitError.embeddingFailed("CountingRoutingProvider: embed() not used")
        }

        func embedFloat(_ text: String) async throws -> [Float] {
            lock.withLock { _calls += 1 }
            return text.hasPrefix("target") ? [1.0, 0.0] : [0.0, 1.0]
        }
    }

    /// Eight tokens: two windows at window 4 / overlap 0.
    static let eightTokens = "target a b c d e f g"

    func makeRecord(_ id: String, _ text: String) -> CorpusContentRecord {
        CorpusContentRecord(id: id, revision: 1,
            digest: CorpusContentDigest.digest(text), text: text,
            filedAt: Date(timeIntervalSince1970: 1_000))
    }
}
