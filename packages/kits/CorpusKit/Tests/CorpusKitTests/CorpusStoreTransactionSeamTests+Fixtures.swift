import CorpusKitProviders
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SubstrateTypes
import Testing
@testable import CorpusKit
import CorpusKitTestSupport

extension CorpusStoreTransactionSeamTests {
    // MARK: - Caller-row store seams

    /// A committed index-state row with fixed fields; the test names its bitmap.
    func seamState(_ contentID: String, bitmap: Int64, revision: Int64 = 1) -> CorpusIndexState {
        CorpusIndexState(
            contentID: contentID, revision: revision, digest: "digest-\(contentID)",
            indexVersion: 2, appliedCursor: nil, updatedAt: ContentEngineAccountingFoundationTests.fixedNow, operationalBitmap: bitmap)
    }

    /// Commits index-state rows through the public checkpoint write, outside any caller transaction.
    func commitStates(_ states: [CorpusIndexState], to storage: ContentEngineAccountingFoundationTests.TapStorage) async throws {
        let store = CorpusIndexStateStore(storage: storage)
        for state in states {
            try await store.advance(state)
        }
    }

    /// The timestamp in `column` of `row`, or nil when the column is absent or not a timestamp.
    func seamTimestamp(_ row: StorageRow?, _ column: String) -> Date? {
        if case let .timestamp(value)? = row?[column] { return value }
        return nil
    }

    /// Events a caller-row helper must never issue: a transaction, an open, a table probe or a migration.
    func schemaOrTransactionEvents(_ events: [String]) -> [String] {
        events.filter { event in
            event == "transaction" || event == "open" || event == "openExisting" || event == "hasNoTables"
                || event.hasPrefix("tableExists") || event.hasPrefix("migrate")
                || event.hasPrefix("schemaLedgerVersion")
        }
    }

    /// Thrown from inside a caller transaction to roll every local write back.
    struct SeamRollbackFault: Error {}
}
