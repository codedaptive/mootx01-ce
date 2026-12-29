// CloudKitRefusedTombstoneTests.swift
//
// A tombstone the storage refuses is not applied, on the
// CloudKit engine. LocusKit's inbound seam refuses a peer's erase of a drawer
// this device holds as ever accepted (LOCUSKIT_SPEC § S-3). The refusal must
// reach the pull loop, which counts the record as a conflict, and the delete's
// transaction must commit nothing: no tombstone HLC in `_ck_sync_meta` for a
// delete that did not apply. The Federation twin is `FederationRefusedTombstoneTests`.
//
// Schema-skew replay at enable drops any held record, tombstone or upsert, whose
// apply the storage refuses with `StorageError.constraintViolation`. A refusal
// gives the same answer on every enable, so leaving it queued would keep its
// content on disk until eviction (ruling R-7). Every other failure stays queued.

import Testing
import Foundation
import CloudKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
import ConvergenceKit
@testable import ConvergenceKitCloudKit
@testable import ConvergenceKitCloudKitTestSupport

/// A storage that refuses sync-tagged writes to the `items` table, on the
/// storage and inside its transactions; everything else forwards to `base`.
/// Every `deleteSync` of `items` fails, with the test's own `Refused` error or
/// a given `StorageError` (`failure`). `upsertSync` and `insertSync` of
/// `items` fail only when `upsertFailure` is set, and then with that error.
final class RefusingSyncWriteStorage: Storage, @unchecked Sendable {
    let base: any Storage
    let failure: StorageError?
    let upsertFailure: StorageError?
    init(base: any Storage, failure: StorageError? = nil, upsertFailure: StorageError? = nil) {
        self.base = base; self.failure = failure; self.upsertFailure = upsertFailure
    }

    struct Refused: Error {}

    struct Rows: RowStore {
        let base: any RowStore
        let failure: StorageError?
        let upsertFailure: StorageError?
        func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
            try await base.insert(table: table, values: values)
        }
        func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
            try await base.upsert(table: table, values: values, conflictColumns: conflictColumns)
        }
        func update(table: String, values: [String: TypedValue], where predicate: StoragePredicate) async throws -> Int {
            try await base.update(table: table, values: values, where: predicate)
        }
        func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
            try await base.delete(table: table, where: predicate)
        }
        /// Fails on the application table only, and only when `upsertFailure`
        /// is set (the `appendOnly` and `localWins` arms insert through here); the engine's
        /// side-table inserts write normally.
        func insertSync(table: String, values: [String: TypedValue]) async throws -> RowHandle {
            if table == "items", let upsertFailure { throw upsertFailure }
            return try await base.insertSync(table: table, values: values)
        }
        /// Fails on the application table only, and only when `upsertFailure`
        /// is set; the engine's side-table upserts write normally.
        func upsertSync(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
            if table == "items", let upsertFailure { throw upsertFailure }
            return try await base.upsertSync(table: table, values: values, conflictColumns: conflictColumns)
        }
        /// Fails on the application table only; the engine's side tables
        /// (the skew queue's own cleanup) delete normally.
        func deleteSync(table: String, where predicate: StoragePredicate) async throws -> Int {
            guard table == "items" else { return try await base.deleteSync(table: table, where: predicate) }
            if let failure { throw failure }
            throw Refused()
        }
        func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
                   limit: Int?, offset: Int?) async throws -> [StorageRow] {
            try await base.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
        }
        func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
            try await base.count(table: table, where: predicate)
        }
    }

    struct Transaction: StorageTransaction {
        let rowStore: any RowStore
        let blobStore: any BlobStore
        let auditLog: any AuditLog
    }

    var configuration: EstateConfiguration { base.configuration }
    var rowStore: any RowStore { Rows(base: base.rowStore, failure: failure, upsertFailure: upsertFailure) }
    var blobStore: any BlobStore { base.blobStore }
    var auditLog: any AuditLog { base.auditLog }
    var observer: any StorageObserver { base.observer }
    var datasetStore: any DatasetStore { get throws { try base.datasetStore } }
    func open(schema: SchemaDeclaration) async throws { try await base.open(schema: schema) }
    func close() async { await base.close() }
    func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot {
        try await base.captureInventorySnapshot(limits: limits)
    }
    func currentSchemaVersion() async throws -> Int { try await base.currentSchemaVersion() }
    func currentSchemaVersion(for kitID: String) async throws -> Int { try await base.currentSchemaVersion(for: kitID) }
    func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        try await base.renameSchemaKit(from: oldKitID, to: newKitID)
    }
    func migrate(to schema: SchemaDeclaration) async throws { try await base.migrate(to: schema) }
    func openExisting(schema: SchemaDeclaration) async throws { try await base.openExisting(schema: schema) }
    func openExistingForUpgrade(schema: SchemaDeclaration) async throws { try await base.openExistingForUpgrade(schema: schema) }
    func tableExists(_ name: String) async throws -> Bool { try await base.tableExists(name) }
    func transaction<T: Sendable>(isolation: IsolationLevel,
                                  _ block: @Sendable (any StorageTransaction) async throws -> T) async throws -> T {
        try await base.transaction(isolation: isolation) { [failure, upsertFailure] txn in
            try await block(Transaction(rowStore: Rows(base: txn.rowStore, failure: failure, upsertFailure: upsertFailure),
                                        blobStore: txn.blobStore, auditLog: txn.auditLog))
        }
    }
}

@Suite("CloudKit: a sync write the storage refuses is not applied")
struct CloudKitRefusedTombstoneTests {

    private func makeStorage() async throws -> (raw: any Storage, refusing: RefusingSyncWriteStorage) {
        let raw = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await raw.open(schema: SchemaDeclaration(kitID: "TestKit", version: 1, tables: [
            TableDeclaration(name: "items", columns: [.uuid("id"), .text("note"), .bitmap("flags")],
                             primaryKey: ["id"])], indices: [], migrations: []))
        try await CloudKitStateActor.ensureSyncMetaTable(storage: raw)
        return (raw, RefusingSyncWriteStorage(base: raw))
    }

    private func record(_ id: UUID, delete: Bool, at time: Int64) -> DecodedRecord {
        var decoded = DecodedRecord(
            table: "items", rowKey: id,
            values: delete ? [:] : ["id": .uuid(id), "note": .text("kept"), "flags": .bitmap(0)],
            syncMeta: SyncMeta(hlc: HLC(physicalTime: time, logicalCount: 0, nodeID: 1),
                               schemaVersion: 1, kitID: "TestKit"))
        decoded.isTombstone = delete
        return decoded
    }

    @Test("every tombstone arm throws a refused delete, keeps the row and writes no tombstone HLC",
          arguments: [ConflictPolicy.remoteWins, .lastWriterWinsByHLC, .fieldLevelLWW])
    func refusedTombstoneIsNotApplied(policy: ConflictPolicy) async throws {
        let (raw, refusing) = try await makeStorage()
        let engine = CloudKitStateActor(containerIdentifier: nil)
        let table = SyncedTable(name: "items", primaryKeyColumn: "id", conflictPolicy: policy)
        let id = UUID()
        try await engine.applyInbound(record(id, delete: false, at: 500), syncedTable: table, storage: raw)

        await #expect(throws: RefusingSyncWriteStorage.Refused.self, "\(policy): the refusal reaches the pull loop") {
            try await engine.applyInbound(record(id, delete: true, at: 1000), syncedTable: table, storage: refusing)
        }
        #expect(try await raw.rowStore.count(table: "items", where: nil) == 1, "\(policy): the row survives")
        let deleted = try await raw.rowStore.query(table: "_ck_sync_meta", where: .and([
            .eq(Column(table: "_ck_sync_meta", name: "primary_key"), .text(id.uuidString)),
            .eq(Column(table: "_ck_sync_meta", name: "is_deleted"), .int(1)),
        ]))
        #expect(deleted.isEmpty, "\(policy): no tombstone HLC for a delete that did not apply")
    }

    /// The legacy `CKRecord.ID` deletion fan-out (PullCycle) counts a refused
    /// delete as a conflict and keeps the row.
    @Test("a legacy CKRecord.ID deletion the storage refuses is counted as a conflict by the pull")
    func refusedLegacyDeletionIsCounted() async throws {
        let raw = try await TwoEstateFixture.makeStorage()
        let refusing = RefusingSyncWriteStorage(base: raw)
        let cloud = CloudZoneFake()
        let engine = CloudKitSyncEngine(containerIdentifier: nil)
        await engine.stateActor.setTestDatabase(cloud)
        try await engine.enable(manifest: TwoEstateFixture.manifest, storage: refusing)
        let id = UUID()
        let values: [String: TypedValue] = ["id": .uuid(id), "title": .text("kept")]
        _ = try await raw.rowStore.insertSync(table: "items", values: values)
        await cloud.setLegacyDeletions([CKRecord.ID(recordName: id.uuidString, zoneID: TwoEstateFixture.zoneID)])

        let receipt = try await engine.pull()
        #expect(receipt.conflicts == 1, "the refused legacy deletion is counted")
        #expect(try await raw.rowStore.count(table: "items", where: nil) == 1, "the row survives")
        try await engine.disable()
    }

    /// Skew replay at enable: a held tombstone the storage refuses (`constraintViolation`)
    /// leaves the queue. One that fails for a transient reason stays queued for the next
    /// enable. Federation twin: `FederationRefusedTombstoneTests.skewReplayDropsOnlyARefusal`.
    @Test("skew replay drops a refused tombstone and keeps a transiently failed one",
          arguments: [true, false])
    func skewReplayDropsOnlyARefusal(refusal: Bool) async throws {
        let raw = try await TwoEstateFixture.makeStorage()
        try await CloudKitStateActor.ensureSyncMetaTable(storage: raw)
        let failing = RefusingSyncWriteStorage(base: raw, failure: refusal
            ? .constraintViolation(detail: "refused by the storage")
            : .backendError(underlying: "database is locked"))
        let id = UUID()
        let values: [String: TypedValue] = ["id": .uuid(id), "title": .text("kept")]
        _ = try await raw.rowStore.insertSync(table: "items", values: values)
        let tombstone = SyncRecord(table: "items", event: .delete, rowKey: id, values: nil,
                                   hlc: PackedHLC(HLC(physicalTime: 1000, logicalCount: 0, nodeID: 1)),
                                   schemaVersion: 1, kitID: "TestKit", syncDeleted: true)
        try await PendingSkewQueue.enqueue(tombstone, to: raw, sideTable: CKSideSchema.pendingSkewTable,
                                           now: Date(timeIntervalSince1970: 1_767_225_600))

        let engine = CloudKitSyncEngine(containerIdentifier: nil)
        await engine.stateActor.setTestDatabase(CloudZoneFake())
        try await engine.enable(manifest: TwoEstateFixture.manifest, storage: failing)
        let queued = try await raw.rowStore.count(table: CKSideSchema.pendingSkewTable, where: nil)
        #expect(queued == (refusal ? 0 : 1), "refusal=\(refusal): a refusal leaves the queue, a transient failure stays")
        #expect(try await raw.rowStore.count(table: "items", where: nil) == 1, "refusal=\(refusal): the row survives")
        try await engine.disable()
    }

    /// Skew replay at enable: a held upsert the storage refuses
    /// (`constraintViolation`) leaves the queue, as a refused tombstone does;
    /// one that fails for a transient reason stays queued for the next enable
    /// (ruling R-7). Covers the transaction arms (`lastWriterWinsByHLC`,
    /// `fieldLevelLWW`), the plain-upsert arm (`remoteWins`) and the
    /// insert-if-absent arms (`appendOnly`, `localWins`).
    /// Federation twin: `FederationRefusedTombstoneTests.skewReplayDropsARefusedUpsert`.
    @Test("skew replay drops a refused upsert and keeps a transiently failed one",
          arguments: [ConflictPolicy.lastWriterWinsByHLC, .fieldLevelLWW, .remoteWins, .appendOnly, .localWins],
          [true, false])
    func skewReplayDropsARefusedUpsert(policy: ConflictPolicy, refusal: Bool) async throws {
        let raw = try await TwoEstateFixture.makeStorage()
        try await CloudKitStateActor.ensureSyncMetaTable(storage: raw)
        let failing = RefusingSyncWriteStorage(base: raw, upsertFailure: refusal
            ? .constraintViolation(detail: "refused by the storage")
            : .backendError(underlying: "database is locked"))
        let manifest = SyncManifest(
            kitID: "TestKit", schemaVersion: 1,
            zoneIdentifier: TwoEstateFixture.manifest.zoneIdentifier,
            tables: [SyncedTable(name: "items", direction: .bidirectional,
                                 primaryKeyColumn: "id", conflictPolicy: policy)])
        let id = UUID()
        let upsert = SyncRecord(table: "items", event: .insert, rowKey: id,
                                values: SyncValueMap(["id": .uuid(id), "title": .text("held")]),
                                hlc: PackedHLC(HLC(physicalTime: 1000, logicalCount: 0, nodeID: 1)),
                                schemaVersion: 1, kitID: "TestKit")
        try await PendingSkewQueue.enqueue(upsert, to: raw, sideTable: CKSideSchema.pendingSkewTable,
                                           now: Date(timeIntervalSince1970: 1_767_225_600))

        let engine = CloudKitSyncEngine(containerIdentifier: nil)
        await engine.stateActor.setTestDatabase(CloudZoneFake())
        try await engine.enable(manifest: manifest, storage: failing)
        let queued = try await raw.rowStore.count(table: CKSideSchema.pendingSkewTable, where: nil)
        #expect(queued == (refusal ? 0 : 1),
                "\(policy) refusal=\(refusal): a refused upsert leaves the queue, a transient failure stays")
        #expect(try await raw.rowStore.count(table: "items", where: nil) == 0,
                "\(policy) refusal=\(refusal): the held upsert wrote no row")
        try await engine.disable()
    }
}
