// Past 150 lines: the seam's bitmap clears (shared-rows-retained, wholesale, generation wrap and sweep, the failure stop), four tests.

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
    /// The shared-rows-retained clear removes bit 16 and nothing else, and it reads each named ID
    /// once, opening no transaction. A malformed bitmap on a read is skipped, so that row keeps bit 16.
    /// The clear selects on bit 16 alone: a stray bit-16 row without the removed bit is cleared too,
    /// and no row is created or removed.
    @Test func shared_retained_clear_preserves_other_bits() async throws {
        let storage = try await ContentEngineAccountingFoundationTests.migratedStorage(CorpusIndexStateStore.schemaDeclaration)
        let store = CorpusIndexStateStore(storage: storage)
        let coverageAndGeneration: Int64 = (1 << 4) | (3 << 12)
        try await commitStates([
            seamState("r1", bitmap: indexBitRemoved | indexBitSharedRowsRetained | coverageAndGeneration),
            seamState("r2", bitmap: indexBitRemoved | indexBitSharedRowsRetained | indexBitHasDenseText),
            seamState("n1", bitmap: indexBitRemoved),
            seamState("m1", bitmap: indexBitRemoved | indexBitSharedRowsRetained),
            seamState("stray-16", bitmap: indexBitSharedRowsRetained),
        ], to: storage)
        storage.outerHandleRefuses = true
        try await storage.transaction(isolation: .serializable) { txn -> Void in
            storage.events.clear()
            try await store.clearSharedRowsRetained(
                contentIDs: ["r1", "r1", "r2", "n1", "missing"], into: txn.rowStore)
            let updates = storage.events.all.filter { $0 == "update corpus_index_state" }
            #expect(updates.count == 2)
            let r1 = try await store.state(for: "r1", from: txn.rowStore)
            let r2 = try await store.state(for: "r2", from: txn.rowStore)
            let n1 = try await store.state(for: "n1", from: txn.rowStore)
            #expect(r1?.operationalBitmap == indexBitRemoved | coverageAndGeneration)
            #expect(r2?.operationalBitmap == indexBitRemoved | indexBitHasDenseText)
            #expect(n1?.operationalBitmap == indexBitRemoved)
            let missing = try await store.state(for: "missing", from: txn.rowStore)
            #expect(missing == nil)
            #expect(schemaOrTransactionEvents(storage.events.all).isEmpty)

            storage.events.clear()
            let unreadable = ContentEngineAccountingFoundationTests.ReturnedValueRowStore(
                inner: txn.rowStore, targetTable: "corpus_index_state",
                column: "operational_bitmap", value: .null)
            try await store.clearSharedRowsRetained(contentIDs: ["m1"], into: unreadable)
            let malformedUpdates = storage.events.all.filter { $0 == "update corpus_index_state" }
            #expect(malformedUpdates.isEmpty)
            let m1 = try await store.state(for: "m1", from: txn.rowStore)
            #expect(m1?.operationalBitmap == indexBitRemoved | indexBitSharedRowsRetained)
            #expect(schemaOrTransactionEvents(storage.events.all).isEmpty)

            storage.events.clear()
            try await store.clearSharedRowsRetained(contentIDs: ["stray-16"], into: txn.rowStore)
            let strayUpdates = storage.events.all.filter { $0 == "update corpus_index_state" }
            #expect(strayUpdates.count == 1)
            let stray = try await store.state(for: "stray-16", from: txn.rowStore)
            #expect(stray?.operationalBitmap == 0)
            #expect(schemaOrTransactionEvents(storage.events.all).isEmpty)
        }
        storage.outerHandleRefuses = false
        let retained = try await store.sharedRowsRetainedContentIDs()
        #expect(retained == ["m1"])
        let all = try await store.allStates()
        #expect(all.count == 5)
    }

    /// The whole clear and the retained clear are distinct. The retained clear keeps only rows
    /// that are removed AND hold bit 16. The whole clear deletes everything, and an ID-scoped
    /// clear touches no other ID.
    @Test func wholesale_and_retained_clears_remain_distinct() async throws {
        let storage = try await ContentEngineAccountingFoundationTests.migratedStorage(CorpusIndexStateStore.schemaDeclaration)
        let store = CorpusIndexStateStore(storage: storage)
        let rows = [
            seamState("w1", bitmap: indexBitRemoved | indexBitSharedRowsRetained),
            seamState("w2", bitmap: indexBitRemoved),
            seamState("w3", bitmap: indexBitLexicallyIndexed),
            seamState("stray16", bitmap: indexBitSharedRowsRetained),
            seamState("other", bitmap: indexBitLexicallyIndexed),
        ]
        try await commitStates(rows, to: storage)
        storage.outerHandleRefuses = true
        try await storage.transaction(isolation: .serializable) { txn -> Void in
            storage.events.clear()
            try await store.clearAllExceptRetainedTombstones(into: txn.rowStore)
            let survivors = try await store.allStates(from: txn.rowStore).map(\.contentID)
            #expect(survivors == ["w1"])

            for state in rows.dropFirst() {
                try await store.advance(state, into: txn.rowStore)
            }
            try await store.clear(contentID: "w3", into: txn.rowStore)
            let w3 = try await store.state(for: "w3", from: txn.rowStore)
            let other = try await store.state(for: "other", from: txn.rowStore)
            let w1 = try await store.state(for: "w1", from: txn.rowStore)
            #expect(w3 == nil)
            #expect(other != nil)
            #expect(w1 != nil)

            try await store.clearAll(into: txn.rowStore)
            let none = try await store.allStates(from: txn.rowStore)
            #expect(none.isEmpty)
            #expect(schemaOrTransactionEvents(storage.events.all).isEmpty)
        }
        storage.outerHandleRefuses = false
        let retained = try await store.sharedRowsRetainedContentIDs()
        #expect(retained.isEmpty)
    }

    /// The basis generation wraps from 15 to 0 through the caller's handle, a missing or
    /// malformed counter reads as 0, and the sweep clears only the coverage and generation
    /// bits while the lifecycle bits, the retained bit, the digest and the instant stay.
    @Test func generation_wrap_and_sweep_use_same_rows() async throws {
        let storage = try await ContentEngineAccountingFoundationTests.migratedStorage(CorpusIndexStateStore.schemaDeclaration)
        let store = CorpusIndexStateStore(storage: storage)
        try await commitStates([
            seamState("g1", bitmap: indexBitLexicallyIndexed | (1 << 5) | (1 << 4) | (5 << 12)),
            seamState("g2", bitmap: indexBitRemoved | indexBitSharedRowsRetained | (1 << 6) | (2 << 12)),
            seamState("g3", bitmap: indexBitLexicallyIndexed | indexBitHasDenseText),
        ], to: storage)
        storage.outerHandleRefuses = true
        try await storage.transaction(isolation: .serializable) { txn -> Void in
            storage.events.clear()
            let missing = try await store.basisGeneration(from: txn.rowStore)
            #expect(missing == 0)
            var stamps: [Int64] = []
            for _ in 0..<16 {
                let next = try await store.incrementBasisGeneration(into: txn.rowStore)
                stamps.append(next)
            }
            #expect(stamps == [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0])
            let wrapped = try await store.basisGeneration(from: txn.rowStore)
            #expect(wrapped == 0)
            let malformed = ContentEngineAccountingFoundationTests.ReturnedValueRowStore(
                inner: txn.rowStore, targetTable: "corpus_bitmap_generation",
                column: "basis_generation", value: .text("x"))
            let unreadable = try await store.basisGeneration(from: malformed)
            #expect(unreadable == 0)

            for _ in 0..<3 {
                _ = try await store.incrementBasisGeneration(into: txn.rowStore)
            }
            let beforeSweep = try await store.basisGeneration(from: txn.rowStore)
            #expect(beforeSweep == 3)
            try await store.resetGenerationSweep(into: txn.rowStore)
            let afterSweep = try await store.basisGeneration(from: txn.rowStore)
            #expect(afterSweep == 0)
            let g1 = try await store.state(for: "g1", from: txn.rowStore)
            let g2 = try await store.state(for: "g2", from: txn.rowStore)
            let g3 = try await store.state(for: "g3", from: txn.rowStore)
            #expect(g1?.operationalBitmap == indexBitLexicallyIndexed)
            #expect(g1?.revision == 1)
            #expect(g1?.digest == "digest-g1")
            #expect(g1?.updatedAt == ContentEngineAccountingFoundationTests.fixedNow)
            #expect(g2?.operationalBitmap == indexBitRemoved | indexBitSharedRowsRetained)
            #expect(g3?.operationalBitmap == indexBitLexicallyIndexed | indexBitHasDenseText)
            #expect(schemaOrTransactionEvents(storage.events.all).isEmpty)
        }
        storage.outerHandleRefuses = false
    }

    /// A read fault stops every write after it, both in the retained clear and in the sweep,
    /// and the surfaced error is the exact fault. A delete fault stops the single delete.
    @Test func failure_stops_subsequent_writes() async throws {
        let storage = try await ContentEngineAccountingFoundationTests.migratedStorage(CorpusIndexStateStore.schemaDeclaration)
        let store = CorpusIndexStateStore(storage: storage)
        try await commitStates([seamState("f1", bitmap: indexBitRemoved | indexBitSharedRowsRetained)], to: storage)
        storage.outerHandleRefuses = true
        try await storage.transaction(isolation: .serializable) { txn -> Void in
            storage.events.clear()
            storage.failReadTable = "corpus_index_state"
            var retainedFault: Error?
            do {
                try await store.clearSharedRowsRetained(contentIDs: ["f1"], into: txn.rowStore)
            } catch {
                retainedFault = error
            }
            #expect((retainedFault as? ContentEngineAccountingFoundationTests.TapFault) == .readFailed(table: "corpus_index_state"))
            let retainedUpdates = storage.events.all.filter { $0.hasPrefix("update") }
            #expect(retainedUpdates.isEmpty)

            storage.events.clear()
            var sweepFault: Error?
            do {
                try await store.resetGenerationSweep(into: txn.rowStore)
            } catch {
                sweepFault = error
            }
            #expect((sweepFault as? ContentEngineAccountingFoundationTests.TapFault) == .readFailed(table: "corpus_index_state"))
            let counterWrites = storage.events.all.filter { $0 == "upsert corpus_bitmap_generation" }
            #expect(counterWrites.count == 1)
            let sweepUpdates = storage.events.all.filter { $0.hasPrefix("update") }
            #expect(sweepUpdates.isEmpty)

            storage.failReadTable = nil
            storage.failDeleteTable = "corpus_index_state"
            storage.events.clear()
            var deleteFault: Error?
            do {
                try await store.clearAllExceptRetainedTombstones(into: txn.rowStore)
            } catch {
                deleteFault = error
            }
            #expect((deleteFault as? ContentEngineAccountingFoundationTests.TapFault) == .deleteFailed(table: "corpus_index_state"))
            let deletes = storage.events.all.filter { $0.hasPrefix("delete") }
            #expect(deletes.count == 1)
        }
        storage.failDeleteTable = nil
        storage.outerHandleRefuses = false
    }
}
