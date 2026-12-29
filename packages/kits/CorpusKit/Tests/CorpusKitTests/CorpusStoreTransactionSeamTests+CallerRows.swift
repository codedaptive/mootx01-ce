// Past 150 lines: the seam's caller-rows cases (configuration, coverage, index reads, filters, soft remove), five tests each walking one store's helpers through a caller transaction.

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
    @Test func configuration_read_write_invalidate_uses_caller_rows() async throws {
        let storage = try await ContentEngineAccountingFoundationTests.migratedStorage(CorpusProviderConfigurationStore.schemaDeclaration)
        let store = CorpusProviderConfigurationStore(storage: storage)
        storage.outerHandleRefuses = true
        let tokens = try await storage.transaction(isolation: .serializable) { txn -> [String?] in
            storage.events.clear()
            let before = try await store.generationToken(from: txn.rowStore)
            try await store.markCurrent("gen-1", now: ContentEngineAccountingFoundationTests.fixedNow, into: txn.rowStore)
            let written = try await store.generationToken(from: txn.rowStore)
            let raw = try await txn.rowStore.query(
                table: "corpus_provider_configuration", where: nil, orderBy: [], limit: nil, offset: nil)
            #expect(seamTimestamp(raw.first, "updated_at") == ContentEngineAccountingFoundationTests.fixedNow)
            let laterInstant = Date(timeIntervalSince1970: 1_750_000_500)
            try await store.markCurrent("gen-1", now: laterInstant, into: txn.rowStore)
            let rewritten = try await txn.rowStore.query(
                table: "corpus_provider_configuration", where: nil, orderBy: [], limit: nil, offset: nil)
            #expect(rewritten.count == 1)
            #expect(rewritten.first?["singleton_id"] == .int(1))
            #expect(seamTimestamp(rewritten.first, "updated_at") == laterInstant)
            let malformed = ContentEngineAccountingFoundationTests.ReturnedValueRowStore(
                inner: txn.rowStore, targetTable: "corpus_provider_configuration",
                column: "generation_token", value: .blob(Data()))
            let unreadable = try await store.generationToken(from: malformed)
            try await store.invalidate(into: txn.rowStore)
            let cleared = try await store.generationToken(from: txn.rowStore)
            try await store.markCurrent("gen-2", now: ContentEngineAccountingFoundationTests.fixedNow, into: txn.rowStore)
            let remarked = try await store.generationToken(from: txn.rowStore)
            #expect(schemaOrTransactionEvents(storage.events.all).isEmpty)
            return [before, written, unreadable, cleared, remarked]
        }
        #expect(tokens == [nil, "gen-1", nil, nil, "gen-2"])
        storage.outerHandleRefuses = false
        let published = try await store.generationToken()
        #expect(published == "gen-2")
    }

    /// Coverage reads, single-content clear and the full clear run through the caller's handle,
    /// and the reads agree with the public wrappers before any write.
    @Test func coverage_reads_clear_one_all_uses_caller_rows() async throws {
        let storage = try await ContentEngineAccountingFoundationTests.migratedStorage(CorpusProviderCoverageStore.schemaDeclaration)
        let store = CorpusProviderCoverageStore(storage: storage)
        try await store.markCovered([
            (contentID: "c1", modelID: "corpus-lsa-v1", basisDigest: "d1"),
            (contentID: "c1", modelID: "corpus-ri-v1", basisDigest: "d1"),
            (contentID: "c2", modelID: "corpus-lsa-v1", basisDigest: "d1"),
            (contentID: "c3", modelID: "corpus-lsa-v1", basisDigest: "stale"),
        ], now: ContentEngineAccountingFoundationTests.fixedNow)
        let publicCovered = try await store.coveredContentIDs(modelID: "corpus-lsa-v1", basisDigest: "d1")
        storage.outerHandleRefuses = true
        try await storage.transaction(isolation: .serializable) { txn -> Void in
            storage.events.clear()
            let covered = try await store.coveredContentIDs(
                modelID: "corpus-lsa-v1", basisDigest: "d1", from: txn.rowStore)
            #expect(covered == publicCovered)
            #expect(covered == ["c1", "c2"])
            let count = try await store.coveredCount(
                modelID: "corpus-lsa-v1", basisDigest: "d1", from: txn.rowStore)
            #expect(count == 2)
            let c1Before = try await store.coverage(for: "c1", from: txn.rowStore)
            #expect(c1Before == ["corpus-lsa-v1": "d1", "corpus-ri-v1": "d1"])
            try await store.clear(contentID: "c1", into: txn.rowStore)
            let c1After = try await store.coverage(for: "c1", from: txn.rowStore)
            let c2 = try await store.coverage(for: "c2", from: txn.rowStore)
            let c3 = try await store.coverage(for: "c3", from: txn.rowStore)
            #expect(c1After.isEmpty)
            #expect(c2 == ["corpus-lsa-v1": "d1"])
            #expect(c3 == ["corpus-lsa-v1": "stale"])
            let afterClear = try await store.coveredCount(
                modelID: "corpus-lsa-v1", basisDigest: "d1", from: txn.rowStore)
            #expect(afterClear == 1)
            try await store.clearAll(into: txn.rowStore)
            let afterAll = try await store.coveredContentIDs(
                modelID: "corpus-lsa-v1", basisDigest: "d1", from: txn.rowStore)
            #expect(afterAll.isEmpty)
            #expect(schemaOrTransactionEvents(storage.events.all).isEmpty)
        }
        storage.outerHandleRefuses = false
        let published = try await store.coveredCount(modelID: "corpus-lsa-v1", basisDigest: "d1")
        #expect(published == 0)
    }

    /// Index-state reads through the caller's handle match the public reads. The statement
    /// counter moves by one per single read and by one per chunk of distinct IDs, with the
    /// chunk boundary at 900. The public reads delegate and are counted once.
    @Test func index_reads_and_instrumentation_use_caller_rows() async throws {
        let storage = try await ContentEngineAccountingFoundationTests.migratedStorage(CorpusIndexStateStore.schemaDeclaration)
        let store = CorpusIndexStateStore(storage: storage)
        try await commitStates([
            seamState("a", bitmap: indexBitLexicallyIndexed),
            seamState("b", bitmap: indexBitRemoved),
            seamState("c", bitmap: indexBitLexicallyIndexed | indexBitRemoved),
            seamState("d", bitmap: 0),
        ], to: storage)
        let publicAll = try await store.allStates()
        let publicActive = try await store.activeIndexedStates()
        let publicBatch = try await store.states(for: ["a", "b", "zz", "a"])
        storage.outerHandleRefuses = true
        try await storage.transaction(isolation: .serializable) { txn -> Void in
            storage.events.clear()
            let one = try await store.state(for: "a", from: txn.rowStore)
            #expect(one?.operationalBitmap == indexBitLexicallyIndexed)
            let missing = try await store.state(for: "zz", from: txn.rowStore)
            #expect(missing == nil)
            let all = try await store.allStates(from: txn.rowStore)
            #expect(all == publicAll)
            let active = try await store.activeIndexedStates(from: txn.rowStore)
            #expect(active == publicActive)
            let batch = try await store.states(for: ["a", "b", "zz", "a"], from: txn.rowStore)
            #expect(batch == publicBatch)
            #expect(Set(batch.keys) == ["a", "b"])

            var previous = await store.stateReadStatementCount
            _ = try await store.state(for: "a", from: txn.rowStore)
            let afterSingle = await store.stateReadStatementCount
            #expect(afterSingle - previous == 1)
            previous = afterSingle
            for (size, statements) in [(899, 1), (900, 1), (901, 2)] {
                let ids = (0..<size).map { "bulk-\($0)" }
                _ = try await store.states(for: ids, from: txn.rowStore)
                let current = await store.stateReadStatementCount
                #expect(current - previous == statements)
                previous = current
            }
            let duplicated = (0..<900).map { "bulk-\($0)" } + ["bulk-0", "bulk-1", "bulk-2", "bulk-3", "bulk-4"]
            _ = try await store.states(for: duplicated, from: txn.rowStore)
            let deduped = await store.stateReadStatementCount
            #expect(deduped - previous == 1)
            #expect(schemaOrTransactionEvents(storage.events.all).isEmpty)
        }
        storage.outerHandleRefuses = false

        // The public reads delegate and are counted once, not once per layer.
        var previous = await store.stateReadStatementCount
        _ = try await store.state(for: "a")
        let afterPublicSingle = await store.stateReadStatementCount
        #expect(afterPublicSingle - previous == 1)
        previous = afterPublicSingle
        _ = try await store.states(for: (0..<901).map { "bulk-\($0)" })
        let afterPublicBatch = await store.stateReadStatementCount
        #expect(afterPublicBatch - previous == 2)
    }

    /// The active, removed and shared-retained filters over every bit combination that matters
    /// agree between the caller's handle and the public defaults, and match the stated truth table.
    @Test func active_removed_retained_filters_match_public_defaults() async throws {
        let storage = try await ContentEngineAccountingFoundationTests.migratedStorage(CorpusIndexStateStore.schemaDeclaration)
        let store = CorpusIndexStateStore(storage: storage)
        try await commitStates([
            seamState("active", bitmap: indexBitLexicallyIndexed),
            seamState("dense-active", bitmap: indexBitLexicallyIndexed | indexBitHasDenseText),
            seamState("lexical-removed", bitmap: indexBitLexicallyIndexed | indexBitRemoved),
            seamState("removed", bitmap: indexBitRemoved),
            seamState("retained", bitmap: indexBitRemoved | indexBitSharedRowsRetained),
            seamState("stray16", bitmap: indexBitSharedRowsRetained),
            seamState("plain", bitmap: 0),
        ], to: storage)
        let candidates: Set<CorpusContentID> = [
            "active", "dense-active", "lexical-removed", "removed", "retained", "stray16", "plain", "missing",
        ]
        let publicActive = try await store.activeIndexedContentIDs(among: candidates)
        let publicActiveCount = try await store.activeIndexedCount()
        let publicRemoved = try await store.removedContentIDs(among: candidates)
        let publicRetained = try await store.sharedRowsRetainedContentIDs()
        storage.outerHandleRefuses = true
        try await storage.transaction(isolation: .serializable) { txn -> Void in
            storage.events.clear()
            let active = try await store.activeIndexedContentIDs(among: candidates, from: txn.rowStore)
            let activeCount = try await store.activeIndexedCount(from: txn.rowStore)
            let activeStates = try await store.activeIndexedStates(from: txn.rowStore)
            let removed = try await store.removedContentIDs(among: candidates, from: txn.rowStore)
            let retained = try await store.sharedRowsRetainedContentIDs(from: txn.rowStore)
            #expect(active == ["active", "dense-active"])
            #expect(active == publicActive)
            #expect(activeCount == 2)
            #expect(activeCount == publicActiveCount)
            #expect(activeStates.map(\.contentID) == ["active", "dense-active"])
            #expect(removed == ["lexical-removed", "removed", "retained"])
            #expect(removed == publicRemoved)
            #expect(retained == ["retained"])
            #expect(retained == publicRetained)
            #expect(schemaOrTransactionEvents(storage.events.all).isEmpty)
        }
        storage.outerHandleRefuses = false
    }

    /// A soft remove keeps the applied cursor and stamps the caller's instant. An absent ID is a
    /// no-op, and the shared-rows-retained flag adds bit 16 only.
    @Test func soft_remove_keeps_cursor_and_caller_instant() async throws {
        let storage = try await ContentEngineAccountingFoundationTests.migratedStorage(CorpusIndexStateStore.schemaDeclaration)
        let store = CorpusIndexStateStore(storage: storage)
        let laterInstant = Date(timeIntervalSince1970: 1_750_000_500)
        let kept = CorpusIndexState(
            contentID: "s1", revision: 7, digest: "dg", indexVersion: 2,
            appliedCursor: "cursor-9", updatedAt: ContentEngineAccountingFoundationTests.fixedNow,
            operationalBitmap: indexBitLexicallyIndexed | indexBitHasDenseText | (1 << 4) | (3 << 12))
        try await commitStates([kept, seamState("s2", bitmap: indexBitLexicallyIndexed)], to: storage)
        storage.outerHandleRefuses = true
        try await storage.transaction(isolation: .serializable) { txn -> Void in
            storage.events.clear()
            try await store.softRemove(
                contentID: "s1", now: laterInstant, sharedRowsRetained: false, into: txn.rowStore)
            let removed = try await store.state(for: "s1", from: txn.rowStore)
            #expect(removed?.revision == 0)
            #expect(removed?.digest == "")
            #expect(removed?.indexVersion == 0)
            #expect(removed?.appliedCursor == "cursor-9")
            #expect(removed?.updatedAt == laterInstant)
            #expect(removed?.operationalBitmap == indexBitRemoved)
            try await store.softRemove(
                contentID: "nope", now: laterInstant, sharedRowsRetained: false, into: txn.rowStore)
            let absent = try await store.state(for: "nope", from: txn.rowStore)
            #expect(absent == nil)
            try await store.softRemove(
                contentID: "s2", now: laterInstant, sharedRowsRetained: true, into: txn.rowStore)
            let retained = try await store.state(for: "s2", from: txn.rowStore)
            #expect(retained?.operationalBitmap == indexBitRemoved | indexBitSharedRowsRetained)
            #expect(retained?.appliedCursor == nil)
            #expect(schemaOrTransactionEvents(storage.events.all).isEmpty)
        }
        storage.outerHandleRefuses = false
        let published = try await store.state(for: "s1")
        #expect(published?.operationalBitmap == indexBitRemoved)
        #expect(published?.appliedCursor == "cursor-9")
    }
}
