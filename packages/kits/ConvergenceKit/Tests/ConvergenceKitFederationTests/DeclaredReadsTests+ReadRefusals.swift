// DeclaredReadsTests: an undeclared table is never touched, and a refused read is never taken as a default.

import Testing
import Foundation
@testable import ConvergenceKitFederation
@testable import ConvergenceKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory

extension DeclaredReadsTests {
    /// The number of records held in `_fed_pending_skew`, read on the raw storage.
    private func heldCount(in raw: any Storage) async throws -> Int {
        try await raw.rowStore.count(table: FederationStateActor.fedPendingSkewTable, where: nil)
    }

    /// Holds `held` (schema version 2) at the receiver, which runs at version
    /// 1, then disables the receiver and enables it at version 2 behind
    /// `probe`. That enable replays the held record through the probe.
    private func holdThenReplay(_ held: SyncRecord, policy: ConflictPolicy, in engines: PairedEngines,
                                behind probe: RowOpProbeStorage) async throws {
        try await deliver(held, in: engines)
        let holding = try await engines.receiver.pull()
        #expect((holding.conflicts, holding.pulled) == (0, 0), "the newer-schema record is held, not applied")
        #expect(try await heldCount(in: engines.raw) == 1, "the record is held in _fed_pending_skew")
        try await engines.receiver.disable()
        try await engines.receiver.enable(manifest: manifest(policy, version: 2), storage: probe)
    }

    /// A pulled record for a table this manifest does not declare reaches no
    /// row operation of any kind on that table name; the pull counts it as a
    /// conflict and applies nothing.
    @Test("an inbound record for an undeclared table touches no storage")
    func inboundRecordForUndeclaredTableTouchesNoStorage() async throws {
        let relay = FederationRelay()
        let engineA = FederationSyncEngine(relay: relay), engineB = FederationSyncEngine(relay: relay)
        let storageA = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await storageA.open(schema: SchemaDeclaration(kitID: "TestKit", version: 1, tables: [
            TableDeclaration(name: "items", columns: [.uuid("id"), .text("note")], primaryKey: ["id"]),
            TableDeclaration(name: "ghosts", columns: [.uuid("id"), .text("note")], primaryKey: ["id"])]))
        // A declares `ghosts`; B, the same kit, does not.
        try await engineA.enable(manifest: manifest([
            SyncedTable(name: "items", primaryKeyColumn: "id", conflictPolicy: .lastWriterWinsByHLC),
            SyncedTable(name: "ghosts", primaryKeyColumn: "id", conflictPolicy: .lastWriterWinsByHLC)]),
            storage: storageA)
        let probeB = RowOpProbeStorage(base: try await makeRaw())
        try await engineB.enable(manifest: manifest([
            SyncedTable(name: "items", primaryKeyColumn: "id", conflictPolicy: .lastWriterWinsByHLC)]),
            storage: probeB)
        try await engineA.pair(with: engineB, family: HyperplaneFamilySpec(seed: 0x5197_01))
        _ = try await storageA.rowStore.upsert(table: "ghosts",
            values: ["id": .uuid(UUID()), "note": .text("peer value")], conflictColumns: ["id"])
        // The observer fills A's outbox on a background task: push until it ships.
        let pushed = try await pushUntilNonzero(engineA)
        #expect(pushed == 1)

        let receipt = try await engineB.pull()
        #expect(receipt.conflicts == 1, "the undeclared table is refused as one conflict")
        #expect(receipt.pulled == 0, "nothing is applied")
        #expect(probeB.log.calls(on: "ghosts").isEmpty,
                "no row operation reaches the undeclared table: \(probeB.log.calls(on: "ghosts"))")
        try await engineA.disable(); try await engineB.disable()
    }

    /// `.localWins` inserts only when the row is absent. A refused `count` is
    /// not "absent", whichever error case the storage answers. At enable, the
    /// held record's replay fails, so it stays queued and no insert runs; at
    /// pull, the record is one conflict and no insert runs.
    @Test("a refused count in the localWins arm is not swallowed", arguments: RowOpProbeStorage.Refusal.allCases)
    func localWinsCountRefusalIsNotSwallowed(refusal: RowOpProbeStorage.Refusal) async throws {
        let engines = try await pairedEngines(.localWins, family: HyperplaneFamilySpec(seed: 0x5197_02))
        let probe = RowOpProbeStorage(base: engines.raw, refusing: [.init(table: "items", op: .count)],
                                      answering: refusal)
        let insert = RowOpProbeStorage.Call(table: "items", op: .insertSync)

        try await holdThenReplay(record(UUID(), note: "held", at: 1000, version: 2), policy: .localWins,
                                 in: engines, behind: probe)
        #expect(probe.log.calls(on: "items").contains(.init(table: "items", op: .count)),
                "the replay reached the refused count")
        #expect(try await heldCount(in: engines.raw) == 1, "the held record stays queued after a refused count")
        #expect(!probe.log.calls(on: "items").contains(insert), "no insert follows the refused count at replay")
        #expect(try await engines.raw.rowStore.count(table: "items", where: nil) == 0, "replay wrote no row")

        try await deliver(record(UUID(), note: "pulled", at: 2000, version: 2), in: engines)
        let receipt = try await engines.receiver.pull()
        #expect((receipt.conflicts, receipt.pulled) == (1, 0), "the refused count is one conflict, nothing applied")
        #expect(!probe.log.calls(on: "items").contains(insert), "no insert follows the refused count at pull")
        #expect(try await engines.raw.rowStore.count(table: "items", where: nil) == 0, "pull wrote no row")
        try await engines.sender.disable(); try await engines.receiver.disable()
    }

    /// Under fieldLevelLWW a tombstone older than the row's column HLCs loses
    /// (edit beats delete). When `_fed_sync_meta_cols` cannot be read, under
    /// either refusal, the engine cannot know that, so it deletes nothing: the
    /// held tombstone stays queued at enable, and a pulled one is one conflict.
    @Test("a fieldLevelLWW tombstone with unreadable column HLCs deletes nothing",
          arguments: RowOpProbeStorage.Refusal.allCases)
    func fieldLevelLWWTombstoneWithUnreadableColumnHLCsDeletesNothing(refusal: RowOpProbeStorage.Refusal) async throws {
        let engines = try await pairedEngines(.fieldLevelLWW, family: HyperplaneFamilySpec(seed: 0x5197_03))
        let id = UUID()
        try await deliver(record(id, note: "edited", at: 2000), in: engines)
        #expect(try await engines.receiver.pull().pulled == 1, "the edit is applied")
        let probe = RowOpProbeStorage(base: engines.raw, refusing: [
            .init(table: FederationStateActor.fedSyncMetaColsTable, op: .query)], answering: refusal)
        let delete = RowOpProbeStorage.Call(table: "items", op: .deleteSync)

        try await holdThenReplay(record(id, delete: true, at: 1000, version: 2), policy: .fieldLevelLWW,
                                 in: engines, behind: probe)
        #expect(try await heldCount(in: engines.raw) == 1, "the held tombstone stays queued")
        #expect(try await note(of: id, in: engines.raw) == "edited", "the row survives replay")
        #expect(!probe.log.calls(on: "items").contains(delete), "no delete follows the refused read at replay")

        try await deliver(record(id, delete: true, at: 1500, version: 2), in: engines)
        let receipt = try await engines.receiver.pull()
        #expect((receipt.conflicts, receipt.pulled) == (1, 0), "the refused read is one conflict, nothing applied")
        #expect(try await note(of: id, in: engines.raw) == "edited", "the row survives pull")
        #expect(!probe.log.calls(on: "items").contains(delete), "no delete follows the refused read at pull")
        try await engines.sender.disable(); try await engines.receiver.disable()
    }

    /// Under lastWriterWinsByHLC an upsert older than the stored sync HLC
    /// loses. When `_fed_sync_meta` cannot be read, under either refusal, the
    /// engine writes nothing: the held upsert stays queued at enable, and a
    /// pulled one is one conflict.
    @Test("an LWW apply with an unreadable sync HLC writes nothing", arguments: RowOpProbeStorage.Refusal.allCases)
    func lwwApplyWithUnreadableSyncHLCWritesNothing(refusal: RowOpProbeStorage.Refusal) async throws {
        let engines = try await pairedEngines(.lastWriterWinsByHLC, family: HyperplaneFamilySpec(seed: 0x5197_06))
        let id = UUID()
        try await deliver(record(id, note: "fresh", at: 2000), in: engines)
        #expect(try await engines.receiver.pull().pulled == 1, "the fresh value is applied")
        let probe = RowOpProbeStorage(base: engines.raw, refusing: [
            .init(table: FederationStateActor.fedSyncMetaTable, op: .query)], answering: refusal)
        let write = RowOpProbeStorage.Call(table: "items", op: .upsertSync)

        try await holdThenReplay(record(id, note: "stale", at: 1000, version: 2), policy: .lastWriterWinsByHLC,
                                 in: engines, behind: probe)
        #expect(try await heldCount(in: engines.raw) == 1, "the held upsert stays queued")
        #expect(try await note(of: id, in: engines.raw) == "fresh", "replay leaves the value unchanged")
        #expect(!probe.log.calls(on: "items").contains(write), "no write follows the refused read at replay")

        try await deliver(record(id, note: "stale", at: 1500, version: 2), in: engines)
        let receipt = try await engines.receiver.pull()
        #expect((receipt.conflicts, receipt.pulled) == (1, 0), "the refused read is one conflict, nothing applied")
        #expect(try await note(of: id, in: engines.raw) == "fresh", "pull leaves the value unchanged")
        #expect(!probe.log.calls(on: "items").contains(write), "no write follows the refused read at pull")
        try await engines.sender.disable(); try await engines.receiver.disable()
    }
}
