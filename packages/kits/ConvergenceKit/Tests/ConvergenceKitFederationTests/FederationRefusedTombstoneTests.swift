// FederationRefusedTombstoneTests.swift
//
// A tombstone the storage refuses is not applied (ruling R-SYNC A). An engine can
// apply into a storage that refuses a peer's delete. LocusKit's inbound seam does
// this for an erase of a drawer this device holds as ever accepted (LOCUSKIT_SPEC
// § S-3). The refusal must reach the pull loop, which counts the record as a
// conflict. The delete's transaction must commit nothing, so no tombstone HLC is
// written to `_fed_sync_meta`.
//
// Schema-skew replay at enable drops any held record, tombstone or upsert, whose
// apply the storage refuses with `StorageError.constraintViolation`. A refusal gives
// the same answer on every enable, so keeping it queued would hold its content on
// disk until eviction (ruling R-7). Every other failure stays queued.

import Testing
import Foundation
@testable import ConvergenceKitFederation
import ConvergenceKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory

@Suite("Federation: a sync write the storage refuses is not applied")
struct FederationRefusedTombstoneTests {

    private func makeStorage() async throws -> (raw: any Storage, refusing: RefusingSyncWriteStorage) {
        let raw = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await raw.open(schema: SchemaDeclaration(kitID: "TestKit", version: 1, tables: [
            TableDeclaration(name: "items", columns: [.uuid("id"), .text("note"), .bitmap("flags")],
                             primaryKey: ["id"])], indices: [], migrations: []))
        try await FederationStateActor.ensureFedSyncMetaTable(storage: raw)
        return (raw, RefusingSyncWriteStorage(base: raw))
    }

    private func record(_ id: UUID, delete: Bool, at time: Int64) -> SyncRecord {
        SyncRecord(table: "items", event: delete ? .delete : .update, rowKey: id,
                   values: delete ? nil : SyncValueMap(["id": .uuid(id), "note": .text("kept"), "flags": .bitmap(0)]),
                   hlc: PackedHLC(HLC(physicalTime: time, logicalCount: 0, nodeID: 1)),
                   schemaVersion: 1, kitID: "TestKit")
    }

    @Test("every tombstone arm throws a refused delete, keeps the row and writes no tombstone HLC",
          arguments: [ConflictPolicy.remoteWins, .lastWriterWinsByHLC, .fieldLevelLWW])
    func refusedTombstoneIsNotApplied(policy: ConflictPolicy) async throws {
        let (raw, refusing) = try await makeStorage()
        let actor = FederationStateActor()
        let table = SyncedTable(name: "items", primaryKeyColumn: "id", conflictPolicy: policy)
        let id = UUID()
        try await actor.applyInbound(record(id, delete: false, at: 500), syncedTable: table, storage: raw)

        await #expect(throws: RefusingSyncWriteStorage.Refused.self, "\(policy): the refusal reaches the pull loop") {
            try await actor.applyInbound(record(id, delete: true, at: 1000), syncedTable: table, storage: refusing)
        }
        #expect(try await raw.rowStore.count(table: "items", where: nil) == 1, "\(policy): the row survives")
        let deleted = try await raw.rowStore.query(table: "_fed_sync_meta", where: .and([
            .eq(Column(table: "_fed_sync_meta", name: "primary_key"), .text(id.uuidString)),
            .eq(Column(table: "_fed_sync_meta", name: "is_deleted"), .int(1)),
        ]))
        #expect(deleted.isEmpty, "\(policy): no tombstone HLC for a delete that did not apply")
    }

    /// Skew replay at enable: a held tombstone the storage refuses
    /// (`constraintViolation`) leaves the queue, since it would be refused on every
    /// enable. A tombstone that fails for a transient reason stays queued for the next enable.
    @Test("skew replay drops a refused tombstone and keeps a transiently failed one",
          arguments: [true, false])
    func skewReplayDropsOnlyARefusal(refusal: Bool) async throws {
        let (raw, _) = try await makeStorage()
        let failing = RefusingSyncWriteStorage(base: raw, failure: refusal
            ? .constraintViolation(detail: "refused by the storage")
            : .backendError(underlying: "database is locked"))
        let table = SyncedTable(name: "items", primaryKeyColumn: "id")
        let manifest = SyncManifest(kitID: "TestKit", schemaVersion: 1, zoneIdentifier: "skew", tables: [table])
        let actor = FederationStateActor()
        let id = UUID()
        try await actor.applyInbound(record(id, delete: false, at: 500), syncedTable: table, storage: raw)
        try await PendingSkewQueue.enqueue(record(id, delete: true, at: 1000), to: raw,
                                           sideTable: FederationStateActor.fedPendingSkewTable,
                                           now: Date(timeIntervalSince1970: 1_767_225_600))

        let engine = FederationSyncEngine()
        try await engine.enable(manifest: manifest, storage: failing)
        let queued = try await raw.rowStore.count(table: FederationStateActor.fedPendingSkewTable, where: nil)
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
    @Test("skew replay drops a refused upsert and keeps a transiently failed one",
          arguments: [ConflictPolicy.lastWriterWinsByHLC, .fieldLevelLWW, .remoteWins, .appendOnly, .localWins],
          [true, false])
    func skewReplayDropsARefusedUpsert(policy: ConflictPolicy, refusal: Bool) async throws {
        let (raw, _) = try await makeStorage()
        let failing = RefusingSyncWriteStorage(base: raw, upsertFailure: refusal
            ? .constraintViolation(detail: "refused by the storage")
            : .backendError(underlying: "database is locked"))
        let table = SyncedTable(name: "items", primaryKeyColumn: "id", conflictPolicy: policy)
        let manifest = SyncManifest(kitID: "TestKit", schemaVersion: 1, zoneIdentifier: "skew", tables: [table])
        let id = UUID()
        try await PendingSkewQueue.enqueue(record(id, delete: false, at: 1000), to: raw,
                                           sideTable: FederationStateActor.fedPendingSkewTable,
                                           now: Date(timeIntervalSince1970: 1_767_225_600))

        let engine = FederationSyncEngine()
        try await engine.enable(manifest: manifest, storage: failing)
        let queued = try await raw.rowStore.count(table: FederationStateActor.fedPendingSkewTable, where: nil)
        #expect(queued == (refusal ? 0 : 1),
                "\(policy) refusal=\(refusal): a refused upsert leaves the queue, a transient failure stays")
        #expect(try await raw.rowStore.count(table: "items", where: nil) == 0,
                "\(policy) refusal=\(refusal): the held upsert wrote no row")
        try await engine.disable()
    }
}
