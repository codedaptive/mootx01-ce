// KGFactVectorsIndexedTests.swift
//
// KGFact operational bit 14 (`factVectorsIndexed`): the fact twin of drawer
// bit 27. It says the fact's two span vectors exist under the active encoder
// model, and it drives two debt predicates: an active fact with the bit
// clear owes its vectors; a retired fact with the bit set still holds
// vectors that must be deleted.
//
// Failure modes pinned:
//   1. The bit is at position 14 and decodes independently of the five
//      §5.6 axes below it.
//   2. An insert never carries the bit, whatever the caller's value held
//      (a copied or exported bitmap must not claim vectors that do not exist).
//   3. Set and clear touch bit 14 only, and report 0 when nothing changes.
//   4. The debt batch and count see active facts with the bit clear, in id
//      order, paged; retired facts are never owed.
//   5. A retired fact with the bit set is a holder, read in id order, paged;
//      clearing the bit ends it.
//   6. The withdrawal gate admits a prior bitmap carrying the bit.
//   7. `EncoderModelStore.activate` clears the bit on every ACTIVE fact and
//      leaves it on retired holders, whose rows the sweep still has to delete.
//   8. Every retire sets the bit on the retired row (`withdrawKGFact` and the
//      extraction publication's replacement retire), whatever it read before,
//      so a fact whose bit an activation cleared cannot retire with rows the
//      sweep never sees.
//   9. An ACTIVE kg_facts row applied by sync (`SensitivityFilteredStorage`'s
//      inbound `upsertSync` / `insertSync`) arrives with the bit clear: the
//      `vectors` table does not sync, so the receiving device owes the
//      vectors whatever the sending device's bitmap said.
//  10. A RETIRED kg_facts row applied by sync arrives with the bit SET, even
//      when the sender's bitmap had it clear, so a receiving device that had
//      indexed the fact while it was active hands its rows to the sweep.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import SubstrateTypes
@testable import LocusKit

@Suite("KGFact factVectorsIndexed bit 14", .scratchDirectory)
struct KGFactVectorsIndexedTests {

    private let now = Date(timeIntervalSince1970: 1_790_000_000)

    private func fact(_ id: String, operational: Int64 = 0) -> KGFact {
        KGFact(id: id, subject: "s-\(id)", predicate: "p", object: "o",
               sourceDrawerID: "", operationalBitmap: operational, filedAt: now)
    }

    private func store() async throws -> (DrawerStore, any Storage, URL) {
        let url = TestStorage.tempURL()
        let storage = TestStorage.sqlite(url)
        return (try await DrawerStore(storage: storage, now: now), storage, url)
    }

    @Test("bit 14 is the flag, reads false by default and independently of the axes")
    func bitPositionAndDecode() {
        #expect(KGFact.factVectorsIndexedFlag == 1 << 14)
        #expect(fact("a").isFactVectorsIndexed == false)
        // All five §5.6 axes at their widest raws, bit 14 clear.
        let axes: Int64 = 5 | (3 << 4) | (6 << 7) | (6 << 10) | (1 << 13)
        let clear = fact("b", operational: axes)
        #expect(clear.isFactVectorsIndexed == false)
        let set = fact("c", operational: axes | KGFact.factVectorsIndexedFlag)
        #expect(set.isFactVectorsIndexed)
        #expect(set.extractorClass == .federated && set.assertionKind == .contradicted)
        #expect(set.specificity == .instance && set.confidenceBand == .certain && set.isCanonical)
    }

    @Test("an insert never carries bit 14; set and clear touch only bit 14")
    func insertMasksAndSetClearIsolated() async throws {
        let (store, _, url) = try await store()
        let axes: Int64 = 2 | (1 << 13)
        try await store.addKGFact(fact("f1", operational: axes | KGFact.factVectorsIndexedFlag))
        let inserted = try #require(try await store.getKGFact(id: "f1"))
        #expect(inserted.isFactVectorsIndexed == false, "a new row has no vectors yet")
        #expect(inserted.operationalBitmap == axes, "the other operational bits survive the mask")

        #expect(try await store.setFactVectorsIndexed(factID: "f1", indexed: true) == 1)
        #expect(try await store.setFactVectorsIndexed(factID: "f1", indexed: true) == 0, "already set")
        let set = try #require(try await store.getKGFact(id: "f1"))
        #expect(set.isFactVectorsIndexed && set.operationalBitmap == axes | KGFact.factVectorsIndexedFlag)

        #expect(try await store.setFactVectorsIndexed(factID: "f1", indexed: false) == 1)
        let cleared = try #require(try await store.getKGFact(id: "f1"))
        #expect(cleared.operationalBitmap == axes)
        #expect(try await store.setFactVectorsIndexed(factID: "missing", indexed: true) == 0)
    }

    @Test("the debt reads see active facts with bit 14 clear, in id order, paged")
    func debtBatchAndCount() async throws {
        let (store, _, url) = try await store()
        for id in ["f3", "f1", "f2", "f4"] { try await store.addKGFact(fact(id)) }
        try await store.setFactVectorsIndexed(factID: "f2", indexed: true)
        try await store.withdrawKGFact(id: "f4", changedBy: "test", now: now)

        #expect(try await store.countFactVectorDebt() == 2)
        #expect(try await store.factVectorDebtBatch(limit: 10).map(\.id) == ["f1", "f3"])
        #expect(try await store.factVectorDebtBatch(limit: 1).map(\.id) == ["f1"])
        #expect(try await store.factVectorDebtBatch(limit: 10, afterFactID: "f1").map(\.id) == ["f3"])
        #expect(try await store.retiredFactVectorHolders(limit: 10) == ["f4"],
                "a withdrawal sets the bit, so the retired fact is swept once")
        #expect(try await store.countRetiredFactVectorHolders() == 1)
    }

    @Test("withdrawKGFact sets bit 14 on a retired fact whose bit was clear, and keeps every other bit")
    func withdrawalSetsTheBit() async throws {
        let (store, _, url) = try await store()
        let axes: Int64 = 2 | (1 << 13)
        try await store.addKGFact(fact("w1", operational: axes))
        #expect(try #require(try await store.getKGFact(id: "w1")).isFactVectorsIndexed == false)

        try await store.withdrawKGFact(id: "w1", changedBy: "test", now: now)

        let retired = try #require(try await store.getKGFact(id: "w1"))
        #expect(retired.operationalBitmap == axes | KGFact.factVectorsIndexedFlag)
        #expect(try await store.retiredFactVectorHolders(limit: 10) == ["w1"])
        #expect(try await store.countFactVectorDebt() == 0)
    }

    @Test("the extraction publication's replacement retire sets bit 14 on the replaced fact")
    func publicationRetireSetsTheBit() async throws {
        let (store, storage, url) = try await store()
        let recipes = FactExtractorModelStore(storage: storage)
        try await recipes.upsert(FactExtractorModelRow(
            recipeID: "recipe-a", providerID: "test-provider", modelID: "test-model",
            modelVersion: "r1", schemaVersion: "kgfact-extraction-v1",
            extractorKind: "closure", maximumInputCharacters: 16_384,
            maximumFactsPerSource: 16))
        _ = try await recipes.activate(recipeID: "recipe-a")
        let sourceID = TestStorage.tid("publication-source")
        let source = Drawer(id: sourceID, content: "Jack's birthday is June 20th.",
                            parentNodeId: TestStorage.tid("room-publication"),
                            addedBy: "bilby", filedAt: now,
                            embeddingModelID: "test-v1", udcCode: "001")
        try await store.addDrawer(source, now: now)
        func extracted(_ id: String) -> KGFact {
            KGFact(id: id, subject: "Jack", predicate: "birthday", object: "June 20th",
                   sourceDrawerID: sourceID, evidenceQuote: "Jack's birthday is June 20th",
                   extractionSchemaVersion: "kgfact-extraction-v1", filedAt: now)
        }
        // The replaced fact's bit is clear, as it is after an encoder
        // activation cleared it and before the duty re-encoded it.
        try await store.addKGFact(extracted("fact-old"))

        let filed = try await store.publishExtractedFacts(
            sourceID: sourceID, expectedContent: source.content, recipeID: "recipe-a",
            facts: [extracted("fact-new")], now: now)

        #expect(filed == 1)
        let old = try #require(try await store.getKGFact(id: "fact-old"))
        #expect(old.isFactVectorsIndexed, "the retired fact is handed to the sweep")
        #expect(try await store.retiredFactVectorHolders(limit: 10) == ["fact-old"])
        #expect(try await store.factVectorDebtBatch(limit: 10).map(\.id) == ["fact-new"])
    }

    @Test("an active kg_facts row applied by sync arrives with bit 14 clear and every other bit kept")
    func syncedRowArrivesWithTheBitClear() async throws {
        // Device A: the fact is indexed there, so its row carries bit 14.
        let (storeA, storageA, urlA) = try await store()
        let axes: Int64 = 2 | (1 << 13)
        try await storeA.addKGFact(fact("synced", operational: axes))
        try await storeA.setFactVectorsIndexed(factID: "synced", indexed: true)
        var synced = try #require(try await storageA.rowStore.query(
            table: "kg_facts", where: .eq(Column(table: "kg_facts", name: "id"), .text("synced")),
            orderBy: [], limit: 1, offset: nil).first).values
        // `g_state_cluster` is a generated column: it is derived on write, so
        // a synced record never carries it.
        synced["g_state_cluster"] = nil

        // Device B: the row arrives through the sync apply seam, both write
        // paths the engine uses.
        for path in ["upsertSync", "insertSync"] {
            let (storeB, storageB, urlB) = try await store()
            let filtered = SensitivityFilteredStorage(wrapping: storageB, now: TestInstant.clock)
            if path == "upsertSync" {
                _ = try await filtered.rowStore.upsertSync(
                    table: "kg_facts", values: synced, conflictColumns: ["id"])
            } else {
                _ = try await filtered.rowStore.insertSync(table: "kg_facts", values: synced)
            }
            let arrived = try #require(try await storeB.getKGFact(id: "synced"))
            // Bits 17-36 hold the floor this device records on arrival
            // (`KGFact.accessFloorMask`); every other bit is the sender's.
            #expect(arrived.operationalBitmap & ~KGFact.accessFloorMask == axes, "\(path): bit 14 cleared, the axes kept")
            #expect(try await storeB.factVectorDebtBatch(limit: 10).map(\.id) == ["synced"],
                    "\(path): device B owes the vectors")
        }
    }

    @Test("a retired kg_facts row applied by sync arrives with bit 14 set, so this device's rows are swept")
    func syncedRetiredRowArrivesAsAHolder() async throws {
        // Device A retires the fact; its bitmap is then cleared so the record
        // it sends carries bit 14 CLEAR (the sender's value must not decide).
        let (storeA, storageA, urlA) = try await store()
        let axes: Int64 = 2 | (1 << 13)
        try await storeA.addKGFact(fact("retired", operational: axes))
        try await storeA.withdrawKGFact(id: "retired", changedBy: "test", now: now)
        try await storeA.setFactVectorsIndexed(factID: "retired", indexed: false)
        var synced = try #require(try await storageA.rowStore.query(
            table: "kg_facts", where: .eq(Column(table: "kg_facts", name: "id"), .text("retired")),
            orderBy: [], limit: 1, offset: nil).first).values
        synced["g_state_cluster"] = nil

        // Device B indexed the fact while it was active: its local copy
        // carries bit 14 and span rows exist for it.
        let (storeB, storageB, urlB) = try await store()
        try await storeB.addKGFact(fact("retired", operational: axes))
        try await storeB.setFactVectorsIndexed(factID: "retired", indexed: true)
        #expect(try await storeB.retiredFactVectorHolders(limit: 10).isEmpty)

        let filtered = SensitivityFilteredStorage(wrapping: storageB, now: TestInstant.clock)
        _ = try await filtered.rowStore.upsertSync(
            table: "kg_facts", values: synced, conflictColumns: ["id"])

        let arrived = try #require(try await storeB.getKGFact(id: "retired"))
        // The held row's filed-access floor bits (17-36) are this device's
        // (`KGFact.accessFloorMask`): the upsert records it, as it is unrecorded.
        #expect(arrived.operationalBitmap & ~KGFact.accessFloorMask == axes | KGFact.factVectorsIndexedFlag,
                "the retired row arrives with bit 14 set and the axes kept")
        #expect(arrived.operationalBitmap & KGFact.accessFloorRecordedMask != 0, "the held row's floor recorded")
        // The guard: were the inbound rule to clear bit 14 on every row, the
        // retired row would land with it clear and this read would be empty.
        #expect(try await storeB.retiredFactVectorHolders(limit: 10) == ["retired"])
        #expect(try await storeB.countFactVectorDebt() == 0, "a retired fact is never owed")
    }

    @Test("a retired fact keeping bit 14 is a holder; the withdrawal gate admits the bit")
    func retiredHolders() async throws {
        let (store, _, url) = try await store()
        try await store.addKGFact(fact("h1"))
        try await store.addKGFact(fact("h2"))
        try await store.setFactVectorsIndexed(factID: "h1", indexed: true)
        try await store.setFactVectorsIndexed(factID: "h2", indexed: true)
        // Withdrawing a fact whose prior operational bitmap carries bit 14
        // goes through AuditGate; bit 14 lies in the feature_flags bitset slot.
        try await store.withdrawKGFact(id: "h1", changedBy: "test", now: now)

        #expect(try await store.retiredFactVectorHolders(limit: 10) == ["h1"])
        #expect(try await store.countRetiredFactVectorHolders() == 1)
        #expect(try await store.countFactVectorDebt() == 0, "a retired fact is never owed")
        try await store.setFactVectorsIndexed(factID: "h1", indexed: false)
        #expect(try await store.retiredFactVectorHolders(limit: 10).isEmpty)

        // Paging: the read resumes after `afterFactID`, in id order.
        try await store.setFactVectorsIndexed(factID: "h1", indexed: true)
        try await store.withdrawKGFact(id: "h2", changedBy: "test", now: now)
        #expect(try await store.retiredFactVectorHolders(limit: 10) == ["h1", "h2"])
        #expect(try await store.retiredFactVectorHolders(limit: 1) == ["h1"])
        #expect(try await store.retiredFactVectorHolders(limit: 10, afterFactID: "h1") == ["h2"])
        #expect(try await store.retiredFactVectorHolders(limit: 10, afterFactID: "h2").isEmpty)
    }

    @Test("activation clears bit 14 on active facts and keeps it on retired holders")
    func activationPutsActiveFactsBackInDebt() async throws {
        let (store, storage, url) = try await store()
        let registry = EncoderModelStore(storage: storage)
        try await registry.upsert(EncoderModelRow(
            modelID: "model-a", modelVersion: "r1", dim: 4, queryPrefix: "", docPrefix: "",
            pooling: .mean, tokenizerHash: "h", windowWords: 60, overlapDivisor: 2,
            maxSpans: 4, maxSequence: 256))
        for id in ["a1", "a2", "r1"] {
            try await store.addKGFact(fact(id, operational: 1 << 13))
            try await store.setFactVectorsIndexed(factID: id, indexed: true)
        }
        try await store.withdrawKGFact(id: "r1", changedBy: "test", now: now)
        #expect(try await store.countFactVectorDebt() == 0)

        try await registry.activate(modelID: "model-a")

        #expect(try await store.countFactVectorDebt() == 2, "every active fact owes vectors under the new model")
        #expect(try await store.factVectorDebtBatch(limit: 10).map(\.id) == ["a1", "a2"])
        let a1 = try #require(try await store.getKGFact(id: "a1"))
        #expect(a1.operationalBitmap == 1 << 13, "only bit 14 is cleared")
        #expect(try await store.retiredFactVectorHolders(limit: 10) == ["r1"],
                "a retired holder's rows still need deleting, so its bit stays")
    }

}
