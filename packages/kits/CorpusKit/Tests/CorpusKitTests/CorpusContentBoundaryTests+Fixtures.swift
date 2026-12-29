// CorpusContentBoundaryTests fixtures shared by the split files of the suite declared in CorpusContentBoundaryTests.swift.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
@testable import CorpusKit
import CorpusKitTestSupport

extension CorpusContentBoundaryTests {
    // MARK: - The conformance harness
    static let harnessNow = Date(timeIntervalSince1970: 1_700_000_000)

    /// Exercise the full source/store contract against any conformer.
    func exerciseContentStoreConformance(
        _ store: any CorpusContentStore
    ) async throws {
        // 1. Fresh put → revision 1, correct digest, verbatim text back.
        let textA1 = "The first canonical document."
        let recA1 = try await store.put(textA1, id: "doc-a", now: CorpusContentBoundaryTests.harnessNow)
        #expect(recA1.revision == 1)
        #expect(recA1.digest == CorpusContentDigest.digest(textA1))
        #expect(try await store.record(for: "doc-a") == recA1)

        // 2. Idempotent re-put: identical text → same record, NO new change.
        let recA1Again = try await store.put(textA1, id: "doc-a", now: CorpusContentBoundaryTests.harnessNow)
        #expect(recA1Again == recA1)
        let afterIdempotent = try await store.changes(since: nil, limit: 100)
        #expect(afterIdempotent.changes.count == 1)

        // 3. Changed text → revision bump + new digest + journaled upsert.
        let textA2 = "The first canonical document, revised."
        let recA2 = try await store.put(textA2, id: "doc-a", now: CorpusContentBoundaryTests.harnessNow)
        #expect(recA2.revision == 2)
        #expect(recA2.digest != recA1.digest)

        // A second document for enumeration/pagination coverage.
        _ = try await store.put("A second document.", id: "doc-b", now: CorpusContentBoundaryTests.harnessNow)
        #expect(try await store.activeContentIDs() == ["doc-a", "doc-b"])

        // 4. Remove → record gone, remove change carries the removed revision.
        try await store.remove(id: "doc-b", now: CorpusContentBoundaryTests.harnessNow)
        #expect(try await store.record(for: "doc-b") == nil)
        #expect(try await store.activeContentIDs() == ["doc-a"])
        // Removing an absent ID is a no-op.
        try await store.remove(id: "doc-b", now: CorpusContentBoundaryTests.harnessNow)

        // 5. Feed contents in order: upsert(a,1), upsert(a,2), upsert(b,1), remove(b,1).
        let all = try await store.changes(since: nil, limit: 100)
        #expect(all.changes == [
            .upsert(id: "doc-a", revision: 1, digest: recA1.digest),
            .upsert(id: "doc-a", revision: 2, digest: recA2.digest),
            .upsert(id: "doc-b", revision: 1, digest: CorpusContentDigest.digest("A second document.")),
            .remove(id: "doc-b", revision: 1)
        ])

        // 6. Cursor pagination: limit-1 pages walk the same feed; re-reading a
        //    cursor is stable; the final cursor yields an empty batch.
        var cursor: String? = nil
        var paged: [CorpusContentChange] = []
        for _ in 0..<4 {
            let page = try await store.changes(since: cursor, limit: 1)
            #expect(page.changes.count == 1)
            // Stability: the same cursor re-read returns the same page.
            let reread = try await store.changes(since: cursor, limit: 1)
            #expect(reread == page)
            paged.append(contentsOf: page.changes)
            cursor = page.nextCursor
        }
        #expect(paged == all.changes)
        let drained = try await store.changes(since: cursor, limit: 1)
        #expect(drained == .empty)

        // 7. No verbatim text in the change feed (identity/revision/digest only)
        //    — structural: CorpusContentChange has no text field; assert the
        //    digests are digests, not content.
        for change in all.changes {
            if case let .upsert(_, _, digest) = change {
                #expect(digest.count == 64)
                #expect(digest.allSatisfy { $0.isHexDigit })
            }
        }
    }
}
