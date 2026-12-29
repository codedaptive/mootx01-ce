// FactVectorLifecycleTests+Retirement.swift
//
// FactVectorLifecycleTests: retirement through the verb and the sweep, an encoder switch, and the
// batch and sweep moving past a fact or holder that keeps failing (suite declared in FactVectorLifecycleTests.swift).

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

/// A row store whose span-row delete fails for one item and forwards every
/// other call: a `vectors` delete whose predicate names `stuck` as its
/// `item_id` throws. Twin of the Rust `StuckDeleteRowStore`.
private struct StuckDeleteRowStore: RowStore {
    let inner: any RowStore
    let stuck: String

    private func namesStuck(_ predicate: StoragePredicate) -> Bool {
        switch predicate {
        case .and(let clauses): return clauses.contains { namesStuck($0) }
        case .eq(let column, .text(let value)): return column.name == "item_id" && value == stuck
        default: return false
        }
    }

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
        if table == "vectors", namesStuck(predicate) {
            throw StorageError.backendUnavailable(reason: "stuck delete")
        }
        return try await inner.delete(table: table, where: predicate)
    }
    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
               limit: Int?, offset: Int?) async throws -> [StorageRow] {
        try await inner.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
    }
    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
               limit: Int?, offset: Int?, columns: [String]?) async throws -> [StorageRow] {
        try await inner.query(table: table, where: predicate, orderBy: orderBy, limit: limit,
                              offset: offset, columns: columns)
    }
    func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
        try await inner.count(table: table, where: predicate)
    }
}

/// The estate's storage, except that its row store is a
/// `StuckDeleteRowStore`. A vector store over it deletes every item's span
/// rows but `stuck`'s.
private final class StuckDeleteStorage: Storage {
    // A final class, not a struct: SynapseKit's shared VectorStore is keyed on the
    // Storage instance, so a decorator that reaches
    // CorpusKit or SynapseKit must have reference identity.
    let inner: any Storage
    let stuck: String

    init(inner: any Storage, stuck: String) {
        self.inner = inner
        self.stuck = stuck
    }

    var configuration: EstateConfiguration { inner.configuration }
    var rowStore: any RowStore { StuckDeleteRowStore(inner: inner.rowStore, stuck: stuck) }
    var blobStore: any BlobStore { inner.blobStore }
    var auditLog: any AuditLog { inner.auditLog }
    var observer: any StorageObserver { inner.observer }
    func open(schema: SchemaDeclaration) async throws { try await inner.open(schema: schema) }
    func openExisting(schema: SchemaDeclaration) async throws { try await inner.openExisting(schema: schema) }
    func tableExists(_ name: String) async throws -> Bool { try await inner.tableExists(name) }
    func hasNoTables() async throws -> Bool { try await inner.hasNoTables() }
    func schemaLedgerVersion(for kitID: String) async throws -> SchemaLedgerVersion { try await inner.schemaLedgerVersion(for: kitID) }
    func close() async { await inner.close() }
    /// The block's row store is the same decorator over the transaction's
    /// own: the vector store's span deletes run inside blocks
    /// (PERSISTENCEKIT_SPEC B-2a).
    func transaction<T: Sendable>(
        isolation: IsolationLevel,
        _ block: @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T {
        try await inner.transaction(isolation: isolation) { [stuck] txn in
            try await block(DecoratedTransaction(rowStore: StuckDeleteRowStore(inner: txn.rowStore, stuck: stuck), base: txn))
        }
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

extension FactVectorLifecycleTests {
    /// The stub encoder, except that any batch holding a span that mentions
    /// "poison" fails: the batch call fails, and on the per-fact retry only
    /// the poisoned fact fails. Twin of the Rust `PoisonEncoder`.
    private struct PoisonEncoder: SpanEncoder {
        let spec = StubEncoder().spec
        func encodeQuery(_ text: String) async throws -> [Float] { StubEncoder.vector(text) }
        func encodeSpans(_ spans: [String]) async throws -> [[Float]] {
            if spans.contains(where: { $0.contains("poison") }) {
                throw EncoderError.inferenceFailed("poisoned span")
            }
            return spans.map(StubEncoder.vector)
        }
    }

    private func encoderRow(_ modelID: String, _ version: String) -> EncoderModelRow {
        EncoderModelRow(
            modelID: modelID, modelVersion: version, dim: 4, queryPrefix: "", docPrefix: "",
            pooling: .mean, tokenizerHash: modelID, windowWords: 4, overlapDivisor: 2,
            maxSpans: 4, maxSequence: 256)
    }

    @Test("retiring a fact removes its rows and clears its bit")
    func retireRemovesRows() async throws {
        let (kit, handle, store) = try await provision()
        defer { Task { try? await kit.close(handle) } }
        await kit.registerSpanEncoder(StubEncoder(), for: handle)
        try await file(kit, handle, "fact-retire")
        try await file(kit, handle, "fact-keep")
        #expect(try await rows(store, "fact-retire").count == 2)

        try await kit.retireKGFact(handle, rowID: "fact-retire", changedBy: "test", now: Self.now)

        #expect(try await rows(store, "fact-retire").isEmpty)
        #expect(try await rows(store, "fact-keep").count == 2, "another fact's rows survive")
        let retired = try #require(try await kit.ensureKGStore(for: handle, now: Self.now).getKGFact(id: "fact-retire"))
        #expect(!retired.isFactVectorsIndexed)
        let estate = try await kit.estate(for: handle)
        #expect(try await estate.countRetiredFactVectorHolders() == 0)
    }

    @Test("a fact retired outside the verb loses its rows on the next duty batch")
    func retirementOutsideTheVerbIsSweptByTheDuty() async throws {
        let (kit, handle, store) = try await provision()
        defer { Task { try? await kit.close(handle) } }
        await kit.registerSpanEncoder(StubEncoder(), for: handle)
        try await file(kit, handle, "fact-swept")
        // The extraction publication retires through DrawerStore directly,
        // which cannot reach the vector store; this is that path.
        try await kit.ensureKGStore(for: handle, now: Self.now).withdrawKGFact(id: "fact-swept", changedBy: "test", now: Self.now)
        #expect(try await rows(store, "fact-swept").count == 2)
        let estate = try await kit.estate(for: handle)
        #expect(try await estate.countRetiredFactVectorHolders() == 1)
        #expect(try #require(await kit.countDutyDebt(.spanEncode, in: handle, now: Self.now)) >= 1,
                "a retired holder is span-encode duty debt, so the duty is queued to sweep it")

        _ = try await kit.runSpanEncodeBatch(handle: handle, encoder: StubEncoder(), store: store, now: Self.now)

        #expect(try await rows(store, "fact-swept").isEmpty, "the duty batch sweeps the holder")
        #expect(try await estate.countRetiredFactVectorHolders() == 0)
    }

    @Test("with no encoder the batch returns zero and leaves a retired holder in place",
          arguments: ["runFactVectorBatch", "runSpanEncodeBatch"])
    func noEncoderLeavesTheRetiredHolder(_ entry: String) async throws {
        let (kit, handle, store) = try await provision()
        defer { Task { try? await kit.close(handle) } }
        await kit.registerSpanEncoder(StubEncoder(), for: handle)
        try await file(kit, handle, "fact-held")
        try await kit.ensureKGStore(for: handle, now: Self.now).withdrawKGFact(id: "fact-held", changedBy: "test", now: Self.now)

        if entry == "runFactVectorBatch" {
            #expect(try await kit.runFactVectorBatch(handle: handle, encoder: nil, store: store, limit: 8, now: Self.now)
                == FactVectorBatchResult(encoded: 0, reclaimed: 0, failed: 0))
        } else {
            #expect(try await kit.runSpanEncodeBatch(handle: handle, encoder: nil, store: store, now: Self.now) == 0)
        }
        #expect(try await rows(store, "fact-held").count == 2)
        #expect(try await kit.estate(for: handle).countRetiredFactVectorHolders() == 1)
    }

    @Test("an encoder switch then a store retire leaves no rows: the retire hands the fact to the sweep")
    func encoderSwitchThenStoreRetireLeavesNoRows() async throws {
        let (kit, handle, store) = try await provision()
        defer { Task { try? await kit.close(handle) } }
        let storage = try #require(await kit.storages[handle])
        let registry = EncoderModelStore(storage: storage)
        try await registry.upsert(encoderRow(Self.modelID, "v1"))
        try await registry.upsert(encoderRow("next-model-w4", "v2"))
        await kit.registerSpanEncoder(StubEncoder(), for: handle)
        try await file(kit, handle, "fact-switched")
        #expect(try await rows(store, "fact-switched").count == 2)
        let kgStore = try await kit.ensureKGStore(for: handle, now: Self.now)

        try await registry.activate(modelID: "next-model-w4")
        #expect(try #require(try await kgStore.getKGFact(id: "fact-switched")).isFactVectorsIndexed == false,
                "activation put the fact back in debt")
        #expect(try await rows(store, "fact-switched").count == 2, "the replaced model's rows are still there")

        // The extraction publication retires through DrawerStore directly,
        // which cannot reach the vector store; this is that path.
        try await kgStore.withdrawKGFact(id: "fact-switched", changedBy: "test", now: Self.now)
        #expect(try #require(try await kgStore.getKGFact(id: "fact-switched")).isFactVectorsIndexed,
                "the retire hands the fact to the sweep")
        let estate = try await kit.estate(for: handle)
        #expect(try await estate.countRetiredFactVectorHolders() == 1)

        _ = try await kit.runSpanEncodeBatch(handle: handle, encoder: StubEncoder(), store: store, now: Self.now)

        #expect(try await rows(store, "fact-switched").isEmpty, "the replaced model's rows are deleted")
        #expect(try await rows(store, "fact-switched", model: "next-model-w4").isEmpty)
        #expect(try #require(try await kgStore.getKGFact(id: "fact-switched")).isFactVectorsIndexed == false)
        #expect(try await estate.countRetiredFactVectorHolders() == 0)
    }

    @Test("a fact that always fails at the lowest id does not stop the next fact being paid")
    func aFailingFactDoesNotStopTheNextOne() async throws {
        let (kit, handle, store) = try await provision()
        defer { Task { try? await kit.close(handle) } }
        try await file(kit, handle, "fact-a-poison", subject: "poison")
        try await file(kit, handle, "fact-b-good")
        let encoder = PoisonEncoder()

        let first = try await kit.runFactVectorBatch(handle: handle, encoder: encoder, store: store,
                                                     limit: 1, now: Self.now)
        #expect(first.encoded == 0 && first.failed == 1, "the lowest id fails")
        let second = try await kit.runFactVectorBatch(handle: handle, encoder: encoder, store: store,
                                                      limit: 1, now: Self.now)
        #expect(second.encoded == 1 && second.failed == 0, "the next fact is paid")
        #expect(try await rows(store, "fact-b-good").count == 2)

        let third = try await kit.runFactVectorBatch(handle: handle, encoder: encoder, store: store,
                                                     limit: 1, now: Self.now)
        #expect(third.encoded == 0 && third.failed == 1, "the cursor wrapped to the failing fact")
        let poisoned = try #require(try await kit.ensureKGStore(for: handle, now: Self.now).getKGFact(id: "fact-a-poison"))
        #expect(poisoned.isFactVectorsIndexed == false, "it stays owed")
    }

    @Test("a holder whose delete always fails at the lowest id does not stop the next holder being swept")
    func aStuckHolderDoesNotStopTheNextOne() async throws {
        let (kit, handle, store) = try await provision()
        defer { Task { try? await kit.close(handle) } }
        await kit.registerSpanEncoder(StubEncoder(), for: handle)
        try await file(kit, handle, "fact-a-stuck")
        try await file(kit, handle, "fact-b-swept")
        // Retire both through DrawerStore, which cannot reach the vector
        // store, so both stay holders for the sweep.
        let kgStore = try await kit.ensureKGStore(for: handle, now: Self.now)
        for id in ["fact-a-stuck", "fact-b-swept"] {
            try await kgStore.withdrawKGFact(id: id, changedBy: "test", now: Self.now)
        }
        let estate = try await kit.estate(for: handle)
        #expect(try await estate.countRetiredFactVectorHolders() == 2)
        let storage = try #require(await kit.storages[handle])
        let stuckStore = VectorStore(storage: StuckDeleteStorage(inner: storage, stuck: "fact-a-stuck"))

        let first = try await kit.runFactVectorBatch(handle: handle, encoder: StubEncoder(), store: stuckStore,
                                                     limit: 1, now: Self.now)
        #expect(first.reclaimed == 0 && first.failed == 1, "the lowest holder's delete fails")
        let second = try await kit.runFactVectorBatch(handle: handle, encoder: StubEncoder(), store: stuckStore,
                                                      limit: 1, now: Self.now)
        #expect(second.reclaimed == 1 && second.failed == 0, "the next holder is swept")
        #expect(try await rows(store, "fact-b-swept").isEmpty)
        #expect(try #require(try await kgStore.getKGFact(id: "fact-b-swept")).isFactVectorsIndexed == false)

        let third = try await kit.runFactVectorBatch(handle: handle, encoder: StubEncoder(), store: stuckStore,
                                                     limit: 1, now: Self.now)
        #expect(third.reclaimed == 0 && third.failed == 1, "the cursor wrapped to the stuck holder")
        #expect(try await rows(store, "fact-a-stuck").count == 2, "its rows are still there")
        #expect(try #require(try await kgStore.getKGFact(id: "fact-a-stuck")).isFactVectorsIndexed,
                "it stays a holder")
    }
}
