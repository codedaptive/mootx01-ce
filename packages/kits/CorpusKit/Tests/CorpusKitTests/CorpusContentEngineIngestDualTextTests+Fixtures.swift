// CorpusContentEngineIngestDualTextTests fixtures: the helpers, fakes and fixtures its test files share.

import Foundation
import Testing
@testable import CorpusKit
import CorpusKitTestSupport

extension CorpusContentEngineIngestDualTextTests {
    func makeStandaloneEngine() async throws -> CorpusContentEngine {
        let storage = try makeScratchStorage()
        // standaloneOn: handles all schema migrations internally.
        return try await CorpusContentEngine(standaloneOn: storage)
    }
}
