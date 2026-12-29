// FactVectorLifecycleTests+RegistryHolders.swift
//
// FactVectorLifecycleTests: a holder whose encoder lanes cannot be read (registry unreadable, no
// lane known, storage gone) keeps its rows and bit 14 (suite declared in FactVectorLifecycleTests.swift).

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

/// How a `ScriptedRegistryRowStore` answers `encoder_models` reads: as the
/// store does (`read`, the start state, so provisioning seeds and reads the
/// registry as usual), by failing (`fail`), or with no row (`empty`).
private actor RegistryReadSwitch {
    enum Mode { case read, fail, empty }
    private(set) var mode = Mode.read
    func set(_ next: Mode) { mode = next }
}

/// A row store that answers `encoder_models` reads as its switch says and
/// forwards every other call: the encoder registry read
/// (`EncoderModelStore.all()`) behind a fact's encoder lanes throws, or
/// names no model. Twin of the Rust `ScriptedRegistryRowStore`.
private struct ScriptedRegistryRowStore: RowStore {
    let inner: any RowStore
    let registry: RegistryReadSwitch

    /// Nil when the read goes to the store; otherwise the scripted answer.
    private func scripted(_ table: String) async throws -> [StorageRow]? {
        guard table == "encoder_models" else { return nil }
        switch await registry.mode {
        case .read: return nil
        case .fail: throw StorageError.backendUnavailable(reason: "encoder registry unreadable")
        case .empty: return []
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
        try await inner.delete(table: table, where: predicate)
    }
    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
               limit: Int?, offset: Int?) async throws -> [StorageRow] {
        if let rows = try await scripted(table) { return rows }
        return try await inner.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
    }
    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
               limit: Int?, offset: Int?, columns: [String]?) async throws -> [StorageRow] {
        if let rows = try await scripted(table) { return rows }
        return try await inner.query(table: table, where: predicate, orderBy: orderBy, limit: limit,
                                     offset: offset, columns: columns)
    }
    func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
        try await inner.count(table: table, where: predicate)
    }
}

/// An estate storage whose row store is a `ScriptedRegistryRowStore`.
/// Provisioned over, it is the storage the kit retains for the estate, so
/// the kit's own encoder lane read goes through it.
private final class ScriptedRegistryStorage: Storage {
    // A final class, not a struct: SynapseKit's shared VectorStore is keyed on the
    // Storage instance, so a decorator that reaches
    // CorpusKit or SynapseKit must have reference identity.
    let inner: any Storage
    let registry: RegistryReadSwitch

    init(inner: any Storage, registry: RegistryReadSwitch) {
        self.inner = inner
        self.registry = registry
    }

    var configuration: EstateConfiguration { inner.configuration }
    var rowStore: any RowStore { ScriptedRegistryRowStore(inner: inner.rowStore, registry: registry) }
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
        try await inner.transaction(isolation: isolation, block)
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

/// Drops the estate's retained storage while the estate stays registered,
/// so the handle is mounted with no storage. Production never builds this
/// state; the test uses it to reach the no-storage branch.
fileprivate extension GeniusLocusKit {
    func dropRetainedStorage(_ handle: EstateHandle) {
        storages[handle] = nil
    }
}

extension FactVectorLifecycleTests {

    /// A GLK estate provisioned over a `ScriptedRegistryStorage`, whose
    /// encoder registry reads the returned switch scripts.
    private func provisionScriptedRegistry() async throws
        -> (GeniusLocusKit, EstateHandle, VectorStore, RegistryReadSwitch) {
        let registry = RegistryReadSwitch()
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let handle = try await kit.provision(
            newDatabase: try await newEstateDatabase(storage),
            storage: ScriptedRegistryStorage(inner: storage, registry: registry),
            owner: OwnerCredentials(ownerIdentifier: "owner-fact-vectors"),
            params: EstateProvisionParams(
                estateName: "Fact Vector Registry Estate", kind: .glk,
                zoomWindowLow: 1, zoomWindowHigh: 10,
                frameworkProfile: "KnowledgeWork", syncMode: .none),
            embeddingModels: [.deterministic], now: Self.now)
        let store = try #require(await kit.vectorStores[handle])
        return (kit, handle, store, registry)
    }

    @Test("a holder whose encoder registry cannot be read keeps its bit 14 until the registry reads again")
    func anUnreadableRegistryLeavesTheHolder() async throws {
        let (kit, handle, store, registry) = try await provisionScriptedRegistry()
        defer { Task { try? await kit.close(handle) } }
        await kit.registerSpanEncoder(StubEncoder(), for: handle)
        try await file(kit, handle, "fact-unread")
        let kgStore = try await kit.ensureKGStore(for: handle, now: Self.now)
        try await kgStore.withdrawKGFact(id: "fact-unread", changedBy: "test", now: Self.now)
        let estate = try await kit.estate(for: handle)
        #expect(try await rows(store, "fact-unread").count == 2)

        await registry.set(.fail)
        await #expect(throws: (any Error).self, "the lane read throws, so the delete throws") {
            try await kit.deleteFactVectors(handle, store: store, factID: "fact-unread")
        }
        let batch = try await kit.runFactVectorBatch(handle: handle, encoder: StubEncoder(), store: store,
                                                     limit: 4, now: Self.now)
        #expect(batch.reclaimed == 0 && batch.failed == 1, "the sweep counts the holder failed")
        #expect(try #require(try await kgStore.getKGFact(id: "fact-unread")).isFactVectorsIndexed,
                "bit 14 stays set")
        #expect(try await estate.retiredFactVectorHolders(limit: 4, afterFactID: nil) == ["fact-unread"],
                "the sweep still selects it")

        await registry.set(.read)
        let retry = try await kit.runFactVectorBatch(handle: handle, encoder: StubEncoder(), store: store,
                                                     limit: 4, now: Self.now)
        #expect(retry.reclaimed == 1 && retry.failed == 0, "a later sweep reclaims it")
        #expect(try await rows(store, "fact-unread").isEmpty)
        #expect(try await estate.countRetiredFactVectorHolders() == 0)
    }

    @Test("a holder with rows but no encoder lane known keeps its rows and its bit 14")
    func aLanelessHolderKeepsItsBit() async throws {
        let (kit, handle, store, registry) = try await provisionScriptedRegistry()
        defer { Task { try? await kit.close(handle) } }
        // No encoder registered and, once scripted, a registry read that
        // names no model: the lane read names no lane. The rows are written
        // directly, as an encoder that is no longer known would have left
        // them.
        try await file(kit, handle, "fact-laneless")
        let kgStore = try await kit.ensureKGStore(for: handle, now: Self.now)
        let fact = try #require(try await kgStore.getKGFact(id: "fact-laneless"))
        let vectors = FactVectorHalves.texts(of: fact).map(StubEncoder.vector)
        try await store.writeSpanVectors(
            itemID: fact.id, modelID: Self.modelID, modelVersion: "v1",
            spans: FactVectorHalves.inputs(for: fact, vectors: vectors), filedAt: Self.now)
        try await kgStore.withdrawKGFact(id: "fact-laneless", changedBy: "test", now: Self.now)
        let estate = try await kit.estate(for: handle)
        #expect(try await estate.countRetiredFactVectorHolders() == 1, "the retire set bit 14")
        await registry.set(.empty)
        let lanes = await kit.encoderLaneModelIDs(for: handle)
        #expect(lanes.isEmpty)

        await #expect(throws: (any Error).self, "no lane is known, so the delete throws") {
            try await kit.deleteFactVectors(handle, store: store, factID: "fact-laneless")
        }
        let batch = try await kit.runFactVectorBatch(handle: handle, encoder: StubEncoder(), store: store,
                                                     limit: 4, now: Self.now)
        #expect(batch.reclaimed == 0 && batch.failed == 1, "the sweep counts the holder failed")
        #expect(try await rows(store, "fact-laneless").count == 2, "its rows are still there")
        #expect(try #require(try await kgStore.getKGFact(id: "fact-laneless")).isFactVectorsIndexed,
                "bit 14 stays set")
        #expect(try await estate.retiredFactVectorHolders(limit: 4, afterFactID: nil) == ["fact-laneless"],
                "the sweep still selects it")
    }

    @Test("a holder whose estate storage is gone keeps its bit 14: the lane read throws")
    func aHolderWithNoRetainedStorageKeepsItsBit() async throws {
        let (kit, handle, store) = try await provision()
        defer { Task { try? await kit.close(handle) } }
        await kit.registerSpanEncoder(StubEncoder(), for: handle)
        try await file(kit, handle, "fact-unstored")
        let kgStore = try await kit.ensureKGStore(for: handle, now: Self.now)
        try await kgStore.withdrawKGFact(id: "fact-unstored", changedBy: "test", now: Self.now)
        let estate = try await kit.estate(for: handle)

        await kit.dropRetainedStorage(handle)
        await #expect(throws: GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)) {
            try await kit.deleteFactVectors(handle, store: store, factID: "fact-unstored")
        }
        #expect(try await rows(store, "fact-unstored").count == 2, "no lane was deleted")
        #expect(try #require(try await kgStore.getKGFact(id: "fact-unstored")).isFactVectorsIndexed,
                "bit 14 stays set")
        #expect(try await estate.retiredFactVectorHolders(limit: 4, afterFactID: nil) == ["fact-unstored"])
    }
}
