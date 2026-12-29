// CorpusTests fixtures shared by the split files of the suite declared in CorpusTests.swift.

import CorpusKitTestSupport
import CorpusKitProviders
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import QueueKit
import SubstrateTypes
import Testing
@testable import CorpusKit

extension CorpusTests {
    // MARK: - Helpers
    static func makeCorpus() async throws -> Corpus {
        let storage = try await runBlockingTestWork { try makeScratchStorage() }
        return try await Corpus(storage: storage)
    }

    static let fixedNow = Date(timeIntervalSinceReferenceDate: 1_000_000)
}
