import CorpusKit
import CorpusKitTestSupport
@_spi(Testing) import CorpusKitProviders
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SQLite3
import Testing

@Suite("Wing lexicon batch fold", .scratchDirectory)
struct WingLexiconFoldBatchTests {

    /// SPEC "Wing PPMI lexicon" (the batch upserts references with `now`), INTERFACE:67-75; twin: wing_lexicon_fold_batch_tests/timestamps.rs wing_lexicon_writes_the_absolute_instant_in_milliseconds.
    @Test func lexiconWritesStoreTheSuppliedInstantAsText() async throws {
        let now = Date(timeIntervalSince1970: 9_000_000)
        let wing = "2f17c1ab-86b5-48a1-9d46-80e077660701"
        let documents = (0..<3).map { i in
            WingLexiconDocument(id: "timestamp-\(i)", revision: 1, digest: "digest-\(i)",
                text: "harbour ferry tide", rawState: 0, rawSensitivity: 0)
        }
        let formatter = ISO8601DateFormatter()
        formatter.formatOptions = [.withInternetDateTime, .withFractionalSeconds]
        for operation in 0..<4 {
            let (storage, store, url) = try await prepared()
            switch operation {
            case 0:
                try await storage.transaction(isolation: .serializable) { tx in
                    try await store.foldMutations(wingID: wing, changes: documents.map {
                        WingLexiconChange(sourceID: $0.id, previous: nil, current: $0)
                    }, now: now, into: tx.rowStore)
                }
            case 1:
                try await store.markDirty(wingID: wing, reason: "timestampProbe", now: now)
            case 2:
                _ = try await store.rebuild(wingID: wing, membershipRevision: "members", cohort: documents,
                    now: now, stillCurrent: { true })
            default:
                _ = try await store.foldBatch(wingID: wing, membershipRevision: "members", documents: documents, now: now)
            }
            var db: OpaquePointer?
            #expect(try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READONLY, nil) == SQLITE_OK)
            let handle = try #require(db)
            var statement: OpaquePointer?
            let sql = "SELECT updated_at, typeof(updated_at) FROM corpus_provider_counts UNION ALL SELECT updated_at, typeof(updated_at) FROM corpus_provider_count_references"
            #expect(sqlite3_prepare_v2(handle, sql, -1, &statement, nil) == SQLITE_OK)
            let query = try #require(statement)
            var count = 0
            while sqlite3_step(query) == SQLITE_ROW {
                let raw = try #require(sqlite3_column_text(query, 0))
                let kind = try #require(sqlite3_column_text(query, 1))
                let text = String(cString: raw)
                #expect(String(cString: kind) == "text", "operation \(operation)")
                #expect(formatter.date(from: text) == now, "operation \(operation): \(text)")
                count += 1
            }
            #expect(count == (operation == 1 ? 1 : 4), "operation \(operation)")
            sqlite3_finalize(query)
            sqlite3_close(handle)
            await discard(storage, url)
        }
    }

}
