// CloudKitDeclaredReadsTests.swift
//
// A storage may refuse every row operation on a table that is not declared on
// that instance. The CloudKit engine must never read such a refusal as a
// default ("no row", "no HLC") and act on it, and a table a pulled record names
// outside the manifest is refused before any row operation reaches it. The
// read-failure gates run under both `StorageError.invalidQuery` and
// `constraintViolation`: skew replay drops a held record only when the write
// that applies it is refused, so a refused read keeps it queued whatever its
// error case.
//
// Every gate drives the public engine (`enable`, `pull`) against the cloud
// fake and reads the receipt, the skew queue and the rows.
//
// Federation twins: `DeclaredReadsTests`. Rust twins carry the Federation
// names in snake_case.

import Testing
import Foundation
import CloudKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
import ConvergenceKit
@testable import ConvergenceKitCloudKit
@testable import ConvergenceKitCloudKitTestSupport

@Suite("CloudKit: a refused read is never swallowed, and an undeclared table is never touched")
struct CloudKitDeclaredReadsTests {

    /// A pulled record for a table this manifest does not declare reaches no
    /// row operation of any kind on that table name; the pull counts it as a
    /// conflict and applies nothing. Federation twin:
    /// `DeclaredReadsTests.inboundRecordForUndeclaredTableTouchesNoStorage`.
    @Test("an inbound record for an undeclared table touches no storage")
    func cloudKitInboundRecordForUndeclaredTableTouchesNoStorage() async throws {
        let probe = CloudKitRowOpProbeStorage(base: try await TwoEstateFixture.makeStorage())
        let cloud = CloudZoneFake()
        let engine = CloudKitSyncEngine(containerIdentifier: nil)
        await engine.stateActor.setTestDatabase(cloud)
        try await engine.enable(manifest: TwoEstateFixture.manifest, storage: probe)
        let id = UUID()
        await cloud.seed(record: try CKRecordMapping.record(
            from: ["id": .uuid(id), "title": .text("peer value")],
            table: "ghosts", rowKey: id,
            hlc: HLC(physicalTime: 5000, logicalCount: 0, nodeID: 1),
            schemaVersion: 1, kitID: "TestKit", zone: TwoEstateFixture.zoneID))

        let receipt = try await engine.pull()
        #expect(receipt.conflicts == 1, "the undeclared table is refused as one conflict")
        #expect(receipt.pulled == 0, "nothing is applied")
        #expect(probe.log.calls(on: "ghosts").isEmpty,
                "no row operation reaches the undeclared table: \(probe.log.calls(on: "ghosts"))")
        try await engine.disable()
    }

    /// `TwoEstateFixture.manifest`'s zone and `items` table under `policy`, at
    /// `version`.
    private func manifest(_ policy: ConflictPolicy, version: Int) -> SyncManifest {
        SyncManifest(kitID: "TestKit", schemaVersion: version,
                     zoneIdentifier: TwoEstateFixture.manifest.zoneIdentifier,
                     tables: [SyncedTable(name: "items", direction: .bidirectional, primaryKeyColumn: "id",
                                          conflictPolicy: policy)])
    }

    /// An `items` row as the cloud fake serves it.
    private func cloudRow(_ id: UUID, title: String, at time: Int64, version: Int) throws -> CKRecord {
        try CKRecordMapping.record(
            from: ["id": .uuid(id), "title": .text(title)], table: "items", rowKey: id,
            hlc: HLC(physicalTime: time, logicalCount: 0, nodeID: 1),
            schemaVersion: version, kitID: "TestKit", zone: TwoEstateFixture.zoneID)
    }

    /// An `items` tombstone as the cloud fake serves it.
    private func cloudTombstone(_ id: UUID, at time: Int64, version: Int) -> CKRecord {
        CKRecordMapping.tombstoneRecord(
            rowKey: id, table: "items", kitID: "TestKit",
            deleteHLC: HLC(physicalTime: time, logicalCount: 0, nodeID: 1),
            schemaVersion: version, zone: TwoEstateFixture.zoneID)
    }

    /// The number of records held in `_ck_pending_skew`, read on the raw storage.
    private func heldCount(in raw: any Storage) async throws -> Int {
        try await raw.rowStore.count(table: CKSideSchema.pendingSkewTable, where: nil)
    }

    /// The `title` of the `items` row `id`, or nil when the row is absent.
    private func title(of id: UUID, in raw: any Storage) async throws -> String? {
        let rows = try await raw.rowStore.query(table: "items", where:
            .eq(Column(table: "items", name: "id"), .uuid(id)))
        guard let row = rows.first, case .text(let title)? = row["title"] else { return nil }
        return title
    }

    /// An engine at schema version 1 under `policy` first applies `applied`,
    /// when given, then holds `held` (schema version 2) in `raw`'s
    /// `_ck_pending_skew`, and is disabled. `held` carries the same record ID
    /// as `applied`, so it replaces it in the cloud fake; the returned fake
    /// serves `held` on every later pull.
    private func hold(_ held: CKRecord, after applied: CKRecord?, policy: ConflictPolicy,
                      on raw: any Storage) async throws -> CloudZoneFake {
        let cloud = CloudZoneFake()
        let holding = CloudKitSyncEngine(containerIdentifier: nil)
        await holding.stateActor.setTestDatabase(cloud)
        try await holding.enable(manifest: manifest(policy, version: 1), storage: raw)
        if let applied {
            await cloud.seed(record: applied)
            #expect(try await holding.pull().pulled == 1, "the version-1 record is applied")
        }
        await cloud.seed(record: held)
        let holdingReceipt = try await holding.pull()
        #expect((holdingReceipt.conflicts, holdingReceipt.pulled) == (0, 0),
                "the newer-schema record is held, not applied")
        #expect(try await heldCount(in: raw) == 1, "the record is held in _ck_pending_skew")
        try await holding.disable()
        return cloud
    }

    /// A fresh engine over `cloud`, enabled at schema version 2 behind
    /// `probe`. That enable replays the held record through the probe.
    private func replay(behind probe: CloudKitRowOpProbeStorage, policy: ConflictPolicy,
                        cloud: CloudZoneFake) async throws -> CloudKitSyncEngine {
        let engine = CloudKitSyncEngine(containerIdentifier: nil)
        await engine.stateActor.setTestDatabase(cloud)
        try await engine.enable(manifest: manifest(policy, version: 2), storage: probe)
        return engine
    }

    /// `.localWins` inserts only when the row is absent. A refused `count` is
    /// not "absent", whichever error case the storage answers. The engine
    /// first holds a schema-version-2 record while it runs at version 1; a
    /// fresh engine then enables at version 2 behind the probe, whose replay
    /// of the held record fails, so it stays queued and no insert runs. That
    /// engine's pull fetches the same record (the cloud fake returns the whole
    /// zone on every pull) and counts it as one conflict, again with no
    /// insert. Federation twin:
    /// `DeclaredReadsTests.localWinsCountRefusalIsNotSwallowed`.
    @Test("a refused count in the localWins arm is not swallowed",
          arguments: CloudKitRowOpProbeStorage.Refusal.allCases)
    func cloudKitLocalWinsCountRefusalIsNotSwallowed(refusal: CloudKitRowOpProbeStorage.Refusal) async throws {
        let raw = try await TwoEstateFixture.makeStorage()
        let cloud = try await hold(cloudRow(UUID(), title: "remote", at: 1000, version: 2), after: nil,
                                   policy: .localWins, on: raw)
        let probe = CloudKitRowOpProbeStorage(base: raw, refusing: [.init(table: "items", op: .count)],
                                              answering: refusal)
        let insert = CloudKitRowOpProbeStorage.Call(table: "items", op: .insertSync)

        let engine = try await replay(behind: probe, policy: .localWins, cloud: cloud)
        #expect(probe.log.calls(on: "items").contains(.init(table: "items", op: .count)),
                "the replay reached the refused count")
        #expect(try await heldCount(in: raw) == 1, "the held record stays queued after a refused count")
        #expect(!probe.log.calls(on: "items").contains(insert), "no insert follows the refused count at replay")
        #expect(try await raw.rowStore.count(table: "items", where: nil) == 0, "replay wrote no row")

        let receipt = try await engine.pull()
        #expect((receipt.conflicts, receipt.pulled) == (1, 0), "the refused count is one conflict, nothing applied")
        #expect(!probe.log.calls(on: "items").contains(insert), "no insert follows the refused count at pull")
        #expect(try await raw.rowStore.count(table: "items", where: nil) == 0, "pull wrote no row")
        try await engine.disable()
    }

    /// Under fieldLevelLWW a tombstone older than the row's column HLCs loses
    /// (edit beats delete). When `_ck_sync_meta_cols` cannot be read, under
    /// either refusal, the engine cannot know that, so it deletes nothing: the
    /// held tombstone stays queued at enable, and the pulled one is one
    /// conflict. Federation twin:
    /// `DeclaredReadsTests.fieldLevelLWWTombstoneWithUnreadableColumnHLCsDeletesNothing`.
    @Test("a fieldLevelLWW tombstone with unreadable column HLCs deletes nothing",
          arguments: CloudKitRowOpProbeStorage.Refusal.allCases)
    func cloudKitFieldLevelLWWTombstoneWithUnreadableColumnHLCsDeletesNothing(
        refusal: CloudKitRowOpProbeStorage.Refusal
    ) async throws {
        let raw = try await TwoEstateFixture.makeStorage()
        let id = UUID()
        let cloud = try await hold(cloudTombstone(id, at: 1000, version: 2),
                                   after: cloudRow(id, title: "edited", at: 2000, version: 1),
                                   policy: .fieldLevelLWW, on: raw)
        let probe = CloudKitRowOpProbeStorage(base: raw, refusing: [
            .init(table: CKSideSchema.syncMetaColsTable, op: .query)], answering: refusal)
        let delete = CloudKitRowOpProbeStorage.Call(table: "items", op: .deleteSync)

        let engine = try await replay(behind: probe, policy: .fieldLevelLWW, cloud: cloud)
        #expect(try await heldCount(in: raw) == 1, "the held tombstone stays queued")
        #expect(try await title(of: id, in: raw) == "edited", "the row survives replay")
        #expect(!probe.log.calls(on: "items").contains(delete), "no delete follows the refused read at replay")

        let receipt = try await engine.pull()
        #expect((receipt.conflicts, receipt.pulled) == (1, 0), "the refused read is one conflict, nothing applied")
        #expect(try await title(of: id, in: raw) == "edited", "the row survives pull")
        #expect(!probe.log.calls(on: "items").contains(delete), "no delete follows the refused read at pull")
        try await engine.disable()
    }

    /// Under lastWriterWinsByHLC an upsert older than the stored sync HLC
    /// loses. When `_ck_sync_meta` cannot be read, under either refusal, the
    /// engine writes nothing: the held upsert stays queued at enable, and the
    /// pulled one is one conflict (the pull's batch preload fails and the
    /// per-row read it falls back to is refused too). Federation twin:
    /// `DeclaredReadsTests.lwwApplyWithUnreadableSyncHLCWritesNothing`.
    @Test("an LWW apply with an unreadable sync HLC writes nothing",
          arguments: CloudKitRowOpProbeStorage.Refusal.allCases)
    func cloudKitLWWApplyWithUnreadableSyncHLCWritesNothing(refusal: CloudKitRowOpProbeStorage.Refusal) async throws {
        let raw = try await TwoEstateFixture.makeStorage()
        let id = UUID()
        let cloud = try await hold(cloudRow(id, title: "stale", at: 1000, version: 2),
                                   after: cloudRow(id, title: "fresh", at: 2000, version: 1),
                                   policy: .lastWriterWinsByHLC, on: raw)
        let probe = CloudKitRowOpProbeStorage(base: raw, refusing: [
            .init(table: CKSideSchema.syncMetaTable, op: .query)], answering: refusal)
        let write = CloudKitRowOpProbeStorage.Call(table: "items", op: .upsertSync)

        let engine = try await replay(behind: probe, policy: .lastWriterWinsByHLC, cloud: cloud)
        #expect(try await heldCount(in: raw) == 1, "the held upsert stays queued")
        #expect(try await title(of: id, in: raw) == "fresh", "replay leaves the value unchanged")
        #expect(!probe.log.calls(on: "items").contains(write), "no write follows the refused read at replay")

        let receipt = try await engine.pull()
        #expect((receipt.conflicts, receipt.pulled) == (1, 0), "the refused read is one conflict, nothing applied")
        #expect(try await title(of: id, in: raw) == "fresh", "pull leaves the value unchanged")
        #expect(!probe.log.calls(on: "items").contains(write), "no write follows the refused read at pull")
        try await engine.disable()
    }
}
