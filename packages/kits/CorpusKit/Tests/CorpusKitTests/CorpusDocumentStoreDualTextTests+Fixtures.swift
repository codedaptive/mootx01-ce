// CorpusDocumentStoreDualTextTests fixtures: the helpers, fakes and fixtures its test files share.

import Foundation
import Testing
@testable import CorpusKit
import CorpusKitTestSupport

extension CorpusDocumentStoreDualTextTests {
    func makeStore() async throws -> CorpusDocumentStore {
        // Use the real SQLite backend (same as all other CorpusKit tests).
        let storage = try makeScratchStorage()
        try await storage.migrate(to: CorpusDocumentStore.schemaDeclaration)
        return CorpusDocumentStore(storage: storage)
    }
}
