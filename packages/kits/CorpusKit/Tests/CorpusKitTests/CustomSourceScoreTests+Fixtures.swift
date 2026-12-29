// CustomSourceScoreTests fixtures: the helpers, fakes and fixtures its test files share.

import CorpusKitTestSupport
import Foundation
import Testing
import PersistenceKit
@testable import PersistenceKitSQLite
@testable import CorpusKit
import CorpusKitProviders
import SynapseKit
import EngramLib

extension CustomSourceScoreTests {
    func makeRecord(_ id: String, _ text: String) -> CorpusContentRecord {
        CorpusContentRecord(id: id, revision: 1,
            digest: CorpusContentDigest.digest(text), text: text,
            filedAt: Date(timeIntervalSince1970: 1_000))
    }
}
