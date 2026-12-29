// FactVectorLifecycleTests+DutyReopen.swift
//
// FactVectorLifecycleTests: a close and reopen right after a duty batch's row write or bit 14
// write (suite declared in FactVectorLifecycleTests.swift).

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

/// Records that a transaction made the `kg_facts` read of the
/// `operationalBitmap` column alone: the read `setFactVectorsIndexed` opens
/// its transaction with, which marks that transaction as the bit 14 write.
private actor BitWriteSeen {
    private(set) var seen = false
    func mark() { seen = true }
}

/// A row store that marks `seen` on the bit 14 write's opening read; every
/// call forwards at once.
private struct HeldFactBitRowStore: RowStore {
    let inner: any RowStore
    let seen: BitWriteSeen

    func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try await inner.insert(table: table, values: values)
    }
    func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        try await inner.upsert(table: table, values: values, conflictColumns: conflictColumns)
    }
    func update(table: String, values: [String: TypedValue], where predicate: StoragePredicate) async throws -> Int {
        try await inner.update(table: table, values: values, where: predicate)
    }
    func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
        try await inner.delete(table: table, where: predicate)
    }
    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
               limit: Int?, offset: Int?) async throws -> [StorageRow] {
        try await inner.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
    }
    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
               limit: Int?, offset: Int?, columns: [String]?) async throws -> [StorageRow] {
        if table == "kg_facts", columns == ["operationalBitmap"] { await seen.mark() }
        return try await inner.query(table: table, where: predicate, orderBy: orderBy, limit: limit,
                                     offset: offset, columns: columns)
    }
    func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
        try await inner.count(table: table, where: predicate)
    }
}

/// A transaction whose row store is a `HeldFactBitRowStore`.
private struct HeldFactBitTransaction: StorageTransaction {
    let inner: any StorageTransaction
    let seen: BitWriteSeen

    var rowStore: any RowStore { HeldFactBitRowStore(inner: inner.rowStore, seen: seen) }
    var blobStore: any BlobStore { inner.blobStore }
    var auditLog: any AuditLog { inner.auditLog }
}

/// The estate's storage, except that each transaction runs over a
/// `HeldFactBitTransaction`: an estate provisioned over it awaits `hold`
/// right after a fact's bit 14 write (`setFactVectorsIndexed`, a serializable
/// transaction) commits, before control returns to the caller. The hold sits
/// after the commit, not inside the transaction: a write the test makes while
/// held (the reopen, the retire) would otherwise wait for the held
/// transaction (PERSISTENCEKIT_SPEC B-2a) and never run. Every call outside a
/// transaction forwards at once.
private final class HeldFactBitStorage: Storage {
    // A final class, not a struct: SynapseKit's shared VectorStore is keyed on the
    // Storage instance, so a decorator that reaches
    // CorpusKit or SynapseKit must have reference identity.
    let inner: any Storage
    let hold: @Sendable () async -> Void

    init(inner: any Storage, hold: @escaping @Sendable () async -> Void) {
        self.inner = inner
        self.hold = hold
    }

    var configuration: EstateConfiguration { inner.configuration }
    var rowStore: any RowStore { inner.rowStore }
    var blobStore: any BlobStore { inner.blobStore }
    var auditLog: any AuditLog { inner.auditLog }
    var observer: any StorageObserver { inner.observer }
    func open(schema: SchemaDeclaration) async throws { try await inner.open(schema: schema) }
    func openExisting(schema: SchemaDeclaration) async throws { try await inner.openExisting(schema: schema) }
    func tableExists(_ name: String) async throws -> Bool { try await inner.tableExists(name) }
    func schemaLedgerVersion(for kitID: String) async throws -> SchemaLedgerVersion { try await inner.schemaLedgerVersion(for: kitID) }
    func hasNoTables() async throws -> Bool { try await inner.hasNoTables() }
    func close() async { await inner.close() }
    func transaction<T: Sendable>(
        isolation: IsolationLevel,
        _ block: @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T {
        let seen = BitWriteSeen()
        let result = try await inner.transaction(isolation: isolation) { txn in
            try await block(HeldFactBitTransaction(inner: txn, seen: seen))
        }
        if await seen.seen { await hold() }
        return result
    }
    func currentSchemaVersion() async throws -> Int { try await inner.currentSchemaVersion() }
    func currentSchemaVersion(for kitID: String) async throws -> Int {
        try await inner.currentSchemaVersion(for: kitID)
    }
    func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        try await inner.renameSchemaKit(from: oldKitID, to: newKitID)
    }
    func migrate(to schema: SchemaDeclaration) async throws { try await inner.migrate(to: schema) }
}

/// Holds only once, and only once armed: `claim()` is true for the first
/// call after `arm()` and false for every other, so a hold built on it lets
/// the setup's writes and the reopened estate's writes pass.
private actor ArmedOnce {
    private var armed = false
    func arm() { armed = true }
    func claim() -> Bool {
        defer { armed = false }
        return armed
    }
}

extension FactVectorLifecycleTests {

    @Test("a close and reopen right after a duty batch's row write leaves the fact's bit 14 clear on the reopened estate")
    func aCloseDuringTheDutyRowWriteLeavesTheBitClear() async throws {
        let owner = OwnerCredentials(ownerIdentifier: "owner-fact-vectors-row-reopen")
        let (kit, handle, storage) = try await provisionReopenable(owner)
        // Filed before any encoder is registered: owed.
        try await file(kit, handle, "fact-row-held")
        let gate = Gate()
        let heldStore = VectorStore(storage: HeldVectorsStorage(inner: storage, holding: .afterWrite,
                                                               hold: { await gate.wait() }))
        let batch = Task {
            try await kit.runFactVectorBatch(handle: handle, encoder: StubEncoder(), store: heldStore,
                                             limit: 1, now: Self.now)
        }
        // Held just after the fact's row write commits, before the bit-write
        // fence. No transaction is open, so the reopen runs now.
        await gate.arrived()

        try await kit.close(handle)
        let reopened = try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: Self.now)
        #expect(reopened == handle, "precondition: handles are equal across reopens")

        await gate.open()
        _ = try await batch.value

        // The bit-write fence: `encodeFactVectors` checks the open again
        // after the row write and before the bit 14 write. Without it the
        // write through the estate resolved on entry lands in the storage
        // the reopened estate reads, and the fact reads paid there.
        let fact = try #require(try await kit.ensureKGStore(for: reopened, now: Self.now).getKGFact(id: "fact-row-held"))
        #expect(fact.isFactVectorsIndexed == false, "no bit 14 set after the close")
        #expect(try await kit.estate(for: reopened).countFactVectorDebt() == 1,
                "the fact still owes on the reopened estate")
        try await kit.close(reopened)
    }

    @Test("a close and reopen during a duty batch's bit write runs no reclaim: the reopened estate's sweep owns a fact retired there")
    func aCloseDuringTheDutyBitWriteRunsNoReclaim() async throws {
        let gate = Gate()
        let armed = ArmedOnce()
        let storage = HeldFactBitStorage(
            inner: InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)),
            hold: { if await armed.claim() { await gate.wait() } })
        let owner = OwnerCredentials(ownerIdentifier: "owner-fact-vectors-bit-reopen")
        let kit = GeniusLocusKit()
        let handle = try await kit.provision(
            newDatabase: try await newEstateDatabase(storage),
            storage: storage, owner: owner,
            params: EstateProvisionParams(
                estateName: "Fact Vector Reopen Estate", kind: .glk,
                zoomWindowLow: 1, zoomWindowHigh: 10,
                frameworkProfile: "KnowledgeWork", syncMode: .none),
            embeddingModels: [.deterministic], now: Self.now)
        let store = try #require(await kit.vectorStores[handle])
        // Filed before any encoder is registered: owed.
        try await file(kit, handle, "fact-bit-held")
        await armed.arm()
        let batch = Task {
            try await kit.runFactVectorBatch(handle: handle, encoder: StubEncoder(), store: store,
                                             limit: 1, now: Self.now)
        }
        // Held just after the fact's bit 14 write commits: past the row write
        // and the fence before the bit write, before the reclaim fence.
        await gate.arrived()
        #expect(try await rows(store, "fact-bit-held").count == 2, "precondition: the rows are written")

        try await kit.close(handle)
        let reopened = try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: Self.now)
        #expect(reopened == handle, "precondition: handles are equal across reopens")
        // The encoder lane the reopened estate's deletes walk.
        await kit.registerSpanEncoder(StubEncoder(), for: reopened)
        // Retired on the reopened estate through DrawerStore, which cannot
        // reach the vector store and sets bit 14: a holder for the sweep.
        let kgStore = try await kit.ensureKGStore(for: reopened, now: Self.now)
        try await kgStore.withdrawKGFact(id: "fact-bit-held", changedBy: "test", now: Self.now)
        #expect(try #require(try await kgStore.getKGFact(id: "fact-bit-held")).isFactVectorsIndexed,
                "precondition: the retire made the fact a holder")

        await gate.open()
        _ = try await batch.value

        // The reclaim fence: `encodeFactVectors` checks the open after the
        // bit write and before `reclaimIfRetiredAfterWrite`. Without it the
        // reclaim resolves the handle to the reopened estate, reads the fact
        // retired, deletes its rows through the earlier open's store and
        // clears bit 14 on the reopened estate: the rows gone and the bit
        // clear here.
        #expect(try #require(try await kgStore.getKGFact(id: "fact-bit-held")).isFactVectorsIndexed,
                "no reclaim ran after the close: the retired fact is still a holder")
        #expect(try await rows(store, "fact-bit-held").count == 2, "the rows are left for the sweep")
        let estate = try await kit.estate(for: reopened)
        #expect(try await estate.countRetiredFactVectorHolders() == 1)

        // The reopened estate's own duty batch sweeps the holder, over a
        // vector store on the estate's storage (the reopen registers none).
        let reopenedStore = VectorStore(storage: storage)
        _ = try await kit.runFactVectorBatch(handle: reopened, encoder: StubEncoder(), store: reopenedStore,
                                             limit: 10, now: Self.now)
        #expect(try await rows(reopenedStore, "fact-bit-held").isEmpty, "the sweep deletes the rows")
        #expect(try #require(try await kgStore.getKGFact(id: "fact-bit-held")).isFactVectorsIndexed == false)
        #expect(try await estate.countRetiredFactVectorHolders() == 0)
        try await kit.close(reopened)
    }
}
