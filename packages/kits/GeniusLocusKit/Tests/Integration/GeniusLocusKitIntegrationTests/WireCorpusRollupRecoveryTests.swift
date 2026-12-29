import Foundation
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitInMemory
import PersistenceKitSQLite
import SQLite3
import Testing
import Synchronization
@testable import CorpusKit
@testable import GeniusLocusKit

private extension GeniusLocusKit {
    func holdRoomRollupForRecoveryTest(_ handle: EstateHandle) {
        pendingRoomRollups[handle] = [:]
    }

    func setRoomRollupsInFlightForRecoveryTest(_ handle: EstateHandle, _ count: Int) {
        roomRollupsInFlight[handle] = count
    }
}

@Suite
struct WireCorpusRollupRecoveryTests {
    private func pendingEstate() async throws -> (GeniusLocusKit, EstateHandle, InMemoryStorage, OwnerCredentials) {
        let t0 = Date(timeIntervalSince1970: 1_600_000_000)
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let owner = OwnerCredentials(ownerIdentifier: "rollup-recovery")
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: t0)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: owner, now: t0)
        let estate = try await kit.estate(for: handle)
        for (wing, room) in [("Science", "Lab"), ("Arts", "Studio")] {
            _ = try await estate.capture(
                LocusKit.CaptureFrame(content: "seed drawer", channel: .typed, room: room,
                                      latticeAnchor: .udc("001"), addedBy: "rollup-recovery",
                                      embeddingModelID: "test-model", wing: wing), now: t0)
        }
        try await estate.setMeta(key: GeniusLocusKit.roomRollupPendingMetaKey, value: "1")
        try await EstateFormatStore(storage: storage).stamp(.current, now: t0)
        return (kit, handle, storage, owner)
    }

    @Test(arguments: ["late-meta", "frozen", "mid-burst"])
    func rootRebuildDebtFollowsTheMetaWithNoOwedFlag(scenario: String) async throws {
        let (kit, initial, storage, owner) = try await pendingEstate()
        let t1 = Date(timeIntervalSince1970: 1_700_000_000)
        let t2 = Date(timeIntervalSince1970: 1_800_000_000)
        let t3 = Date(timeIntervalSince1970: 1_900_000_000)
        let initialEstate = try await kit.estate(for: initial)
        if scenario != "mid-burst" {
            try await initialEstate.setMeta(key: GeniusLocusKit.roomRollupPendingMetaKey, value: "0")
        }
        try await kit.wireGLKSubstores(for: initial, backingStorage: storage, embeddingModels: [.deterministic], now: t1)
        let handle: EstateHandle
        if scenario == "frozen" {
            try await initialEstate.setMeta(key: GeniusLocusKit.roomRollupPendingMetaKey, value: "1")
            try await kit.close(initial)
            handle = try await kit.open(storage: storage, owner: owner, frozen: true, now: t1)
            try await kit.wireGLKSubstores(for: handle, backingStorage: storage, embeddingModels: [.deterministic], frozen: true, now: t1)
        } else {
            handle = initial
            if scenario == "late-meta" {
                try await initialEstate.setMeta(key: GeniusLocusKit.roomRollupPendingMetaKey, value: "1")
            } else {
                await kit.holdRoomRollupForRecoveryTest(handle)
            }
        }
        #expect(try await kit.meta(in: handle, key: GeniusLocusKit.roomRollupPendingMetaKey) == "1")
        if scenario == "frozen" {
            #expect(try await kit.dutyDebt(.rootRebuild, in: handle, now: t1) == 0)
            #expect(try await kit.enqueueDuty(.rootRebuild, in: handle, now: t1) == false)
            let report = try await kit.drainDuty(.rootRebuild, in: handle, now: t2)
            #expect(report.unitsPaid == 0)
            #expect(try await kit.meta(in: handle, key: GeniusLocusKit.roomRollupPendingMetaKey) == "1")
        } else {
            #expect(try await kit.dutyDebt(.rootRebuild, in: handle, now: t1) == 1)
            try #require(try await kit.enqueueDuty(.rootRebuild, in: handle, now: t1))
            let report = try await kit.drainDuty(.rootRebuild, in: handle, now: t2)
            let nodes = try await storage.rowStore.query(table: "nodes", where: nil, orderBy: [], limit: nil, offset: nil)
            #expect(!nodes.isEmpty)
            #expect(nodes.allSatisfy { $0["updated_at"] == .timestamp(t2) })
            if scenario == "mid-burst" {
                #expect(report.unitsPaid == 0)
                #expect(await kit.dutyCensusByHandle[handle]?.calm[.rootRebuild]?.nextAttemptAt == t2.addingTimeInterval(60))
                #expect(try await kit.meta(in: handle, key: GeniusLocusKit.roomRollupPendingMetaKey) == "1")
                #expect(try await kit.dutyDebt(.rootRebuild, in: handle, now: t2) == 1)
                try #require(try await kit.enqueueDuty(.rootRebuild, in: handle, now: t3))
                let retry = try await kit.drainDuty(.rootRebuild, in: handle, now: t3)
                #expect(retry.unitsPaid == 0)
                #expect(try await kit.meta(in: handle, key: GeniusLocusKit.roomRollupPendingMetaKey) == "1")
                let retriedNodes = try await storage.rowStore.query(table: "nodes", where: nil, orderBy: [], limit: nil, offset: nil)
                #expect(retriedNodes.allSatisfy { $0["updated_at"] == .timestamp(t3) })
            } else {
                #expect(report.unitsPaid == 1)
                #expect(try await kit.meta(in: handle, key: GeniusLocusKit.roomRollupPendingMetaKey) == "0")
                #expect(try await kit.dutyDebt(.rootRebuild, in: handle, now: t2) == 0)
            }
        }
        try await kit.close(handle)
    }

    @Test
    func serveOpenReturnsBeforeTheRebuildAndTheDutyClearsIt() async throws {
        let (kit, handle, storage, _) = try await pendingEstate()
        let t1 = Date(timeIntervalSince1970: 1_700_000_000)
        let t2 = Date(timeIntervalSince1970: 1_800_000_000)
        #expect(DutyKind.rootRebuild.rawValue == "root-rebuild")
        #expect(DutyKind.residentDuties.contains(.rootRebuild))
        try await kit.wireGLKSubstores(for: handle, backingStorage: storage, embeddingModels: [.deterministic], now: t1)
        #expect(try await kit.meta(in: handle, key: GeniusLocusKit.roomRollupPendingMetaKey) == "1")
        let before = try await storage.rowStore.query(table: "nodes", where: nil, orderBy: [], limit: nil, offset: nil)
        #expect(!before.isEmpty)
        #expect(before.allSatisfy { $0["updated_at"] != .timestamp(t1) })
        #expect(try await kit.dutyDebt(.rootRebuild, in: handle, now: t1) == 1)

        try #require(try await kit.enqueueDuty(.rootRebuild, in: handle, now: t2))
        _ = try await kit.drainDuty(.rootRebuild, in: handle, now: t2)
        #expect(try await kit.meta(in: handle, key: GeniusLocusKit.roomRollupPendingMetaKey) == "0")
        let after = try await storage.rowStore.query(table: "nodes", where: nil, orderBy: [], limit: nil, offset: nil)
        #expect(after.contains { $0["depth"] == .int(0) })
        #expect(after.contains { $0["depth"] == .int(1) })
        #expect(after.contains { $0["depth"] == .int(2) })
        #expect(after.allSatisfy { $0["updated_at"] == .timestamp(t2) })
        #expect(try await kit.dutyDebt(.rootRebuild, in: handle, now: t2) == 0)
        try await kit.close(handle)
    }

    @Test
    func aBusyGateBetweenClaimAndRunLeavesTheRebuildOwed() async throws {
        let (kit, handle, storage, _) = try await pendingEstate()
        let t1 = Date(timeIntervalSince1970: 1_700_000_000)
        let t2 = Date(timeIntervalSince1970: 1_800_000_000)
        try await kit.wireGLKSubstores(for: handle, backingStorage: storage, embeddingModels: [.deterministic], now: t1)
        try #require(try await kit.enqueueDuty(.rootRebuild, in: handle, now: t1))
        kit.foregroundGate.enter()
        let yielded = try await kit.drainDuty(.rootRebuild, in: handle, now: t1)
        #expect(yielded.unitsPaid == 0)
        #expect(try await kit.meta(in: handle, key: GeniusLocusKit.roomRollupPendingMetaKey) == "1")
        #expect(try await kit.dutyDebt(.rootRebuild, in: handle, now: t1) == 1)
        kit.foregroundGate.leave()
        _ = try await kit.enqueueDuty(.rootRebuild, in: handle, now: t2)
        _ = try await kit.drainDuty(.rootRebuild, in: handle, now: t2)
        #expect(try await kit.meta(in: handle, key: GeniusLocusKit.roomRollupPendingMetaKey) == "0")
        #expect(try await kit.dutyDebt(.rootRebuild, in: handle, now: t2) == 0)
        try await kit.close(handle)
    }

    @Test
    func aFailedRebuildLeavesTheFlagAndTheNextOpenRestartsIt() async throws {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent("rebuild-failure-\(UUID().uuidString)")
        defer { try? FileManager.default.removeItem(at: root) }
        let t1 = Date(timeIntervalSince1970: 1_700_000_000)
        let t2 = Date(timeIntervalSince1970: 1_800_000_000)
        let owner = OwnerCredentials(ownerIdentifier: "drain-checkpoint")
        let (kit, initial) = try await openDrainEstate(root, drawers: 2, now: t1)
        try await kit.estate(for: initial).setMeta(key: GeniusLocusKit.roomRollupPendingMetaKey, value: "1")
        try await kit.close(initial)
        let url = root.appendingPathComponent("estate.sqlite")
        let configuration = EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url), encryptionConfig: .plaintext)
        let storage = try SQLiteStorage(configuration: configuration)
        let handle = try await kit.open(storage: storage, owner: owner, now: t1)
        try await kit.wireGLKSubstores(for: handle, backingStorage: storage, embeddingModels: [.deterministic], now: t1)
        #expect(try await kit.dutyDebt(.rootRebuild, in: handle, now: t1) == 1)
        try #require(try await kit.enqueueDuty(.rootRebuild, in: handle, now: t1))
        var db: OpaquePointer?
        #expect(try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READWRITE, nil) == SQLITE_OK)
        let connection = try #require(db)
        defer { sqlite3_close(connection) }
        sqlite3_busy_timeout(connection, 5_000)
        try #require(sqlite3_exec(connection, "ALTER TABLE nodes RENAME TO hidden_nodes", nil, nil, nil) == SQLITE_OK)
        do {
            let report = try await kit.drainDuty(.rootRebuild, in: handle, now: t1)
            #expect(report.unitsPaid == 0)
        } catch {}
        #expect(try await kit.meta(in: handle, key: GeniusLocusKit.roomRollupPendingMetaKey) == "1")
        #expect(try await kit.dutyDebt(.rootRebuild, in: handle, now: t1) == 1)
        try #require(sqlite3_exec(connection, "ALTER TABLE hidden_nodes RENAME TO nodes", nil, nil, nil) == SQLITE_OK)
        try await kit.close(handle)
        let reopenedStorage = try SQLiteStorage(configuration: configuration)
        let reopened = try await kit.open(storage: reopenedStorage, owner: owner, now: t2)
        try await kit.wireGLKSubstores(for: reopened, backingStorage: reopenedStorage, embeddingModels: [.deterministic], now: t2)
        #expect(try await kit.dutyDebt(.rootRebuild, in: reopened, now: t2) == 1)
        try #require(try await kit.enqueueDuty(.rootRebuild, in: reopened, now: t2))
        _ = try await kit.drainDuty(.rootRebuild, in: reopened, now: t2)
        #expect(try await kit.meta(in: reopened, key: GeniusLocusKit.roomRollupPendingMetaKey) == "0")
        let nodes = try await reopenedStorage.rowStore.query(table: "nodes", where: nil, orderBy: [], limit: nil, offset: nil)
        #expect(!nodes.isEmpty)
        #expect(nodes.allSatisfy { $0["updated_at"] == .timestamp(t2) })
        try await kit.close(reopened)
    }

    @Test
    func aHeldGateBetweenContainersStopsTheRebuildAndGivesWay() async throws {
        final class Counter: Sendable {
            let value = Mutex(0)
        }
        let (kit, handle, storage, _) = try await pendingEstate()
        let t1 = Date(timeIntervalSince1970: 1_700_000_000)
        let t2 = Date(timeIntervalSince1970: 1_800_000_000)
        try await kit.wireGLKSubstores(for: handle, backingStorage: storage, embeddingModels: [.deterministic], now: t1)
        try #require(try await kit.enqueueDuty(.rootRebuild, in: handle, now: t1))
        let calls = Counter()
        let gate = kit.foregroundGate
        let yielded = try await ForegroundGate.$rootRebuildStepProbe.withValue({
            if calls.value.withLock({ $0 += 1; return $0 }) == 2 { gate.enter() }
        }) {
            try await kit.drainDuty(.rootRebuild, in: handle, now: t1)
        }
        #expect(calls.value.withLock { $0 } == 2)
        #expect(yielded.unitsPaid == 0)
        #expect(try await kit.meta(in: handle, key: GeniusLocusKit.roomRollupPendingMetaKey) == "1")
        #expect(try await kit.dutyDebt(.rootRebuild, in: handle, now: t1) == 1)
        #expect(await kit.dutyCensusByHandle[handle]?.calm[.rootRebuild] == nil)
        gate.leave()
        try #require(try await kit.enqueueDuty(.rootRebuild, in: handle, now: t2))
        _ = try await kit.drainDuty(.rootRebuild, in: handle, now: t2)
        #expect(try await kit.meta(in: handle, key: GeniusLocusKit.roomRollupPendingMetaKey) == "0")
        #expect(try await kit.dutyDebt(.rootRebuild, in: handle, now: t2) == 0)
        try await kit.close(handle)
    }

    @Test
    func aRollupLandingDuringThePassKeepsTheRebuildOwed() async throws {
        let (kit, handle, storage, _) = try await pendingEstate()
        let t1 = Date(timeIntervalSince1970: 1_700_000_000)
        let t2 = Date(timeIntervalSince1970: 1_800_000_000)
        try await kit.wireGLKSubstores(for: handle, backingStorage: storage, embeddingModels: [.deterministic], now: t1)
        await kit.setRoomRollupsInFlightForRecoveryTest(handle, 1)
        try #require(try await kit.enqueueDuty(.rootRebuild, in: handle, now: t1))
        let overlapped = try await kit.drainDuty(.rootRebuild, in: handle, now: t1)
        #expect(overlapped.unitsPaid == 0)
        #expect(try await kit.meta(in: handle, key: GeniusLocusKit.roomRollupPendingMetaKey) == "1")
        #expect(try await kit.dutyDebt(.rootRebuild, in: handle, now: t1) == 1)
        #expect(await kit.dutyCensusByHandle[handle]?.calm[.rootRebuild] == nil)
        await kit.setRoomRollupsInFlightForRecoveryTest(handle, 0)
        try #require(try await kit.enqueueDuty(.rootRebuild, in: handle, now: t2))
        _ = try await kit.drainDuty(.rootRebuild, in: handle, now: t2)
        #expect(try await kit.meta(in: handle, key: GeniusLocusKit.roomRollupPendingMetaKey) == "0")
        #expect(try await kit.dutyDebt(.rootRebuild, in: handle, now: t2) == 0)
        try await kit.close(handle)
    }

    @Test
    func aBurstEndLeavesTheFlagWhileARebuildIsOwed() async throws {
        try await CorpusContentEngine.$contentDrainClaimLimitForTests.withValue(16) {
            let root = FileManager.default.temporaryDirectory.appendingPathComponent("rebuild-burst-\(UUID().uuidString)")
            defer { try? FileManager.default.removeItem(at: root) }
            let now = Date(timeIntervalSince1970: 1_800_000_000)
            let (kit, initial) = try await openDrainEstate(root, drawers: 10, now: now)
            try await kit.estate(for: initial).setMeta(key: GeniusLocusKit.roomRollupPendingMetaKey, value: "1")
            try await kit.close(initial)
            let configuration = EstateConfiguration(estateID: UUID(),
                backend: .sqlite(url: root.appendingPathComponent("estate.sqlite")), encryptionConfig: .plaintext)
            let storage = try SQLiteStorage(configuration: configuration)
            let handle = try await kit.open(storage: storage, owner: OwnerCredentials(ownerIdentifier: "drain-checkpoint"), now: now)
            try await kit.wireGLKSubstores(for: handle, backingStorage: storage, embeddingModels: [.deterministic], now: now)
            #expect(try await kit.dutyDebt(.rootRebuild, in: handle, now: now) == 1)
            let corpus = try #require(await kit.corpusKits[handle])
            let rider = await corpus.onEncoded
            let passes = PassSizes()
            await corpus.setOnEncoded { ids, session, at in
                await passes.add(ids.count)
                await rider?(ids, session, at)
            }
            let frames = (0..<17).map { i in
                CaptureFrame(content: "burst drawer \(i) harbour ferry tide", channel: .typed,
                    room: "room-\(i % 10)", latticeAnchor: .udc("000"), addedBy: "drain",
                    embeddingModelID: "deterministic", sensitivity: .normal, wing: "bench")
            }
            _ = try await kit.captureBatch(handle, frames, now: now.addingTimeInterval(1_200))
            try await DrainCheckpointTests().encodeAll(kit, handle)
            let sizes = await passes.sizes
            #expect(sizes.count > 1)
            #expect(sizes.max() == 16)
            #expect(try await kit.meta(in: handle, key: GeniusLocusKit.roomRollupPendingMetaKey) == "1")
            try #require(try await kit.enqueueDuty(.rootRebuild, in: handle, now: now))
            _ = try await kit.drainDuty(.rootRebuild, in: handle, now: now)
            #expect(try await kit.meta(in: handle, key: GeniusLocusKit.roomRollupPendingMetaKey) == "0")
            try await kit.close(handle)
        }
    }

    @Test(arguments: [(true, "0"), (false, "1")])
    func theMaintenanceOpenRebuildsInLine(offlineUpgrade: Bool, expectedMeta: String) async throws {
        let (kit, handle, storage, _) = try await pendingEstate()
        let t3 = Date(timeIntervalSince1970: 1_900_000_000)
        if offlineUpgrade {
            try await EstateFormatStore(storage: storage).stamp(.v1_18, now: t3)
            _ = try await GLKMigrationCatalog.upgrade(kit: kit, handle: handle, admission: mintSchemaUpgradeAdmission(), queue: makeInMemoryQueue(), now: t3)
        } else {
            _ = try await GLKMigrationCatalog.prepare(kit: kit, handle: handle, now: t3)
        }
        #expect(try await kit.meta(in: handle, key: GeniusLocusKit.roomRollupPendingMetaKey) == expectedMeta)
        if offlineUpgrade {
            let nodes = try await storage.rowStore.query(table: "nodes", where: nil, orderBy: [], limit: nil, offset: nil)
            #expect(!nodes.isEmpty)
            #expect(nodes.allSatisfy { $0["updated_at"] == .timestamp(t3) })
        }
        try await kit.close(handle)
    }
}
