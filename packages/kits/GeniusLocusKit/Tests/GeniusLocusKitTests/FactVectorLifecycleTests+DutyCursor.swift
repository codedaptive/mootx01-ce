// FactVectorLifecycleTests+DutyCursor.swift
//
// FactVectorLifecycleTests: the fact and sweep cursors and the reopened estate's debt across a
// cancelled batch or a close and reopen during the encode or sweep (suite declared in FactVectorLifecycleTests.swift).

import Testing
import Foundation
import CorpusKit
@testable import SynapseKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitTestSupport
import GeniusLocusKitTestSupport
@testable import LocusKit
@testable import GeniusLocusKit

extension FactVectorLifecycleTests {

    @Test("a duty batch cancelled before its first write leaves the fact cursor where it was")
    func aCancelledDutyBatchLeavesTheCursor() async throws {
        let (kit, handle, store) = try await provision()
        defer { Task { try? await kit.close(handle) } }
        // Two owed facts (filed with no encoder), so a one-fact batch fills
        // its limit and would move the cursor past the fact it read.
        try await file(kit, handle, "fact-cursor-a")
        try await file(kit, handle, "fact-cursor-b")
        #expect(await kit.factVectorCursors[handle] == nil, "precondition: no cursor yet")
        let gate = Gate()
        let encoder = GatedEncoder(gate: gate)

        let batch = Task {
            try await kit.runFactVectorBatch(handle: handle, encoder: encoder, store: store,
                                             limit: 1, now: Self.now)
        }
        await gate.arrived()
        batch.cancel()
        await gate.open()
        let result = try await batch.value

        // The guard: the cursor moves to the last fact `encodeFactVectors`
        // attempted (`paid.lastAttemptedID`), and a batch cancelled before
        // its first write attempted none. Moving it to the page's last id
        // before the encode leaves "fact-cursor-a" here, and the next batch
        // reads past a fact it never wrote.
        #expect(await kit.factVectorCursors[handle] == nil, "the cursor did not move")
        #expect(result.encoded == 0)
        #expect(try await rows(store, "fact-cursor-a").isEmpty, "the cancelled batch wrote nothing")
    }

    @Test("a close and reopen during a duty batch's encode leaves the reopened estate with no fact cursor")
    func aCloseDuringTheDutyEncodeLeavesNoCursor() async throws {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let owner = OwnerCredentials(ownerIdentifier: "owner-fact-vectors-reopen")
        let handle = try await kit.provision(
            newDatabase: try await newEstateDatabase(storage),
            storage: storage, owner: owner,
            params: EstateProvisionParams(
                estateName: "Fact Vector Reopen Estate", kind: .glk,
                zoomWindowLow: 1, zoomWindowHigh: 10,
                frameworkProfile: "KnowledgeWork", syncMode: .none),
            embeddingModels: [.deterministic], now: Self.now)
        let store = try #require(await kit.vectorStores[handle])
        // Two owed facts, so a one-fact batch fills its limit and would move
        // the cursor to the fact it attempted.
        try await file(kit, handle, "fact-reopen-a")
        try await file(kit, handle, "fact-reopen-b")
        let gate = Gate()
        let batch = Task {
            try await kit.runFactVectorBatch(handle: handle, encoder: GatedEncoder(gate: gate),
                                             store: store, limit: 1, now: Self.now)
        }
        await gate.arrived()

        try await kit.close(handle)
        let reopened = try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: Self.now)
        #expect(reopened == handle, "precondition: handles are equal across reopens")

        await gate.open()
        _ = try await batch.value

        // The guard: `runFactVectorBatch` writes the cursor only when the
        // estate's span generation is the one it read on entry. Written
        // unconditionally after the encode, "fact-reopen-a" is the reopened
        // estate's cursor and its next batch reads past a fact it never paid.
        #expect(await kit.factVectorCursors[reopened] == nil,
                "the reopened estate has no fact cursor")
        // The row-write fence: `encodeFactVectors` checks the open after the
        // encode and before each fact's row write. Without it the batch,
        // released after the reopen, writes "fact-reopen-a"'s rows into the
        // earlier open's store (and the bit-write fence after it leaves
        // the bit clear, so only the rows tell).
        #expect(try await rows(store, "fact-reopen-a").isEmpty,
                "no row written after the close")
        let owed = try #require(try await kit.ensureKGStore(for: reopened, now: Self.now).getKGFact(id: "fact-reopen-a"))
        #expect(owed.isFactVectorsIndexed == false, "the fact still owes on the reopened estate")
        try await kit.close(reopened)
    }

    @Test("a close and reopen during a duty batch's sweep leaves the reopened estate with no sweep cursor")
    func aCloseDuringTheDutySweepLeavesNoSweepCursor() async throws {
        let owner = OwnerCredentials(ownerIdentifier: "owner-fact-vectors-sweep-reopen")
        let (kit, handle, storage) = try await provisionReopenable(owner)
        await kit.registerSpanEncoder(StubEncoder(), for: handle)
        // Two holders (paid, then retired through DrawerStore, which cannot
        // reach the vector store), so a one-holder sweep fills its limit and
        // would move the sweep cursor to the holder it read.
        try await file(kit, handle, "fact-sweep-a")
        try await file(kit, handle, "fact-sweep-b")
        let kgStore = try await kit.ensureKGStore(for: handle, now: Self.now)
        for id in ["fact-sweep-a", "fact-sweep-b"] {
            try await kgStore.withdrawKGFact(id: id, changedBy: "test", now: Self.now)
        }
        #expect(try await kit.estate(for: handle).countRetiredFactVectorHolders() == 2,
                "precondition: two holders")
        let gate = Gate()
        let heldStore = VectorStore(storage: HeldVectorsStorage(inner: storage, holding: .delete,
                                                               hold: { await gate.wait() }))
        let batch = Task {
            try await kit.runFactVectorBatch(handle: handle, encoder: StubEncoder(), store: heldStore,
                                             limit: 1, now: Self.now)
        }
        await gate.arrived()

        try await kit.close(handle)
        let reopened = try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: Self.now)
        #expect(reopened == handle, "precondition: handles are equal across reopens")

        await gate.open()
        _ = try await batch.value

        // The guard: `runFactVectorBatch` writes the sweep cursor only when
        // the estate's span generation is the one it read on entry
        // (`isSameOpen`). Written unconditionally after the sweep,
        // "fact-sweep-a" is the reopened estate's sweep cursor and its next
        // sweep reads past a holder it never swept.
        #expect(await kit.retiredFactSweepCursors[reopened] == nil,
                "the reopened estate has no sweep cursor")
        try await kit.close(reopened)
    }

    @Test("a close and reopen during a duty batch's sweep leaves the reopened estate's debt owed and unwritten")
    func aCloseDuringTheDutySweepPaysNoDebtOfTheReopenedEstate() async throws {
        let owner = OwnerCredentials(ownerIdentifier: "owner-fact-vectors-debt-reopen")
        let (kit, handle, storage) = try await provisionReopenable(owner)
        // Filed before any encoder is registered: owed, here and after the
        // reopen (the debt is the stored bit 14).
        try await file(kit, handle, "fact-debt-owed")
        // A holder for the sweep to be held on: paid inline, then retired
        // through DrawerStore, which cannot reach the vector store.
        await kit.registerSpanEncoder(StubEncoder(), for: handle)
        try await file(kit, handle, "fact-debt-held")
        try await kit.ensureKGStore(for: handle, now: Self.now).withdrawKGFact(
            id: "fact-debt-held", changedBy: "test", now: Self.now)
        #expect(try await kit.estate(for: handle).countRetiredFactVectorHolders() == 1,
                "precondition: one holder")
        #expect(try await kit.estate(for: handle).countFactVectorDebt() == 1,
                "precondition: one owed fact")
        let gate = Gate()
        let heldStore = VectorStore(storage: HeldVectorsStorage(inner: storage, holding: .delete,
                                                               hold: { await gate.wait() }))
        let batch = Task {
            try await kit.runFactVectorBatch(handle: handle, encoder: StubEncoder(), store: heldStore,
                                             limit: 1, now: Self.now)
        }
        await gate.arrived()

        try await kit.close(handle)
        let reopened = try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: Self.now)
        #expect(reopened == handle, "precondition: handles are equal across reopens")

        await gate.open()
        let result = try await batch.value

        // The guard: `runFactVectorBatch` ends after the sweep when the
        // estate's span generation is no longer the one it read on entry,
        // and `encodeFactVectors` checks it before each row and bit write.
        // Without the fence, the batch reads the reopened estate's debt
        // (`estate(for:)` resolved after the sweep) and pays it into the
        // store the earlier open handed it: rows written, bit 14 set.
        #expect(result.encoded == 0, "the batch paid nothing after the close")
        #expect(try await rows(heldStore, "fact-debt-owed").isEmpty,
                "the earlier open's store has no rows for the reopened estate's fact")
        let fact = try #require(try await kit.ensureKGStore(for: reopened, now: Self.now).getKGFact(id: "fact-debt-owed"))
        #expect(fact.isFactVectorsIndexed == false, "the fact still owes on the reopened estate")
        try await kit.close(reopened)
    }
}
