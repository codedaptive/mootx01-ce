import Foundation
import GeniusLocusKitTestSupport
import LatticeLib
import LocusKit
import PersistenceKit
import QueueKit
import SubstrateTypes
import Testing
@testable import GeniusLocusKit

// Duty queue refusals: drain batch failures wrapped or passed through, and a committed batch kept
// when the done reply fails.

@Test
func drainDutyWrapsFactsBackfillBatchFailure() async throws {
    let (kit, handle) = try await openEstate(owner: "duty-facts-batch-failure")
    let now = Date(timeIntervalSince1970: 1_700_000_000)
    try #require(try await kit.enqueueDuty(.factsBackfill, in: handle, now: now))
    try await dropDutyFixtureTable("drawers", kit: kit, handle: handle)

    await #expect(throws: GeniusLocusKitError.underlyingEstateFailure(
        reason: "duty facts-backfill: invalid query: query: table drawers not found")) {
        try await kit.drainDuty(.factsBackfill, in: handle, now: now)
    }
    try await kit.close(handle)
}

@Test
func drainDutyPaysBatchWhenDoneReplyFails() async throws {
    struct QueueDroppingProducer: SubjectProducer {
        let pipelineVersion = "duty-test"
        let dropQueue: @Sendable () async throws -> Void
        func subject(forContent content: String) async throws -> String {
            try await dropQueue()
            return "Test subject"
        }
    }

    let (kit, handle) = try await openEstate(owner: "duty-done-reply-failure")
    let now = Date(timeIntervalSince1970: 1_700_000_000)
    let estate = try await kit.estate(for: handle)
    _ = try await estate.captureBatch([
        CaptureFrame(content: "Duty reply fixture", channel: .typed, room: "duty-failure",
            latticeAnchor: LatticeAnchor(udcCode: "000"), addedBy: "test", embeddingModelID: "test-v1")
    ], now: now.addingTimeInterval(-10))
    try await kit.registerSubjectProducer(QueueDroppingProducer {
        try await dropDutyQueueTable(kit: kit, handle: handle)
    }, for: handle)
    try #require(try await kit.enqueueDuty(.subjectBackfill, in: handle, now: now))

    do {
        let report = try await kit.drainDuty(.subjectBackfill, in: handle, now: now)
        #expect(report.jobsRun == 1)
        #expect(report.unitsPaid == 1)
        #expect(report.remainingDebt == 0)
    } catch {
        Issue.record("committed duty batch must not throw on done reply failure: \(error)")
    }
    try await kit.close(handle)
}

@Test(arguments: [
    (kind: DutyKind.subjectBackfill, table: "drawers", count: 1, detail: "query: table drawers not found"),
    (kind: DutyKind.anomalySweep, table: "drawers", count: 1, detail: "query: table drawers not found"),
    (kind: DutyKind.chestRebin, table: "container_fingerprints", count: 500,
     detail: "query: table container_fingerprints not found")
])
func drainDutyPassesThroughBatchFailure(
    _ row: (kind: DutyKind, table: String, count: Int, detail: String)
) async throws {
    let (kit, handle) = try await openEstate(owner: "duty-passthrough-\(row.kind.rawValue)")
    let now = Date(timeIntervalSince1970: 1_700_000_000)
    let estate = try await kit.estate(for: handle)
    _ = try await estate.captureBatch((0..<row.count).map { index in
        CaptureFrame(content: "Duty failure fixture \(index)", channel: .typed, room: "duty-failure",
            latticeAnchor: LatticeAnchor(udcCode: "000"), addedBy: "test", embeddingModelID: "test-v1")
    }, now: now.addingTimeInterval(-10))
    if row.kind == .subjectBackfill {
        try await kit.registerSubjectProducer(DutySubjectProducer(), for: handle)
    }
    try #require(try await kit.enqueueDuty(row.kind, in: handle, now: now))
    try await dropDutyFixtureTable(row.table, kit: kit, handle: handle)

    await #expect(throws: StorageError.invalidQuery(detail: row.detail)) {
        try await kit.drainDuty(row.kind, in: handle, now: now)
    }
    try await kit.close(handle)
}

#if DEBUG
@Test
func chestRebinRunErrorLeavesTheEarlierRoomOwed() async throws {
    final class Probe: @unchecked Sendable {
        let lock = NSLock()
        var calls = 0
        func isSecond() -> Bool { lock.withLock { calls += 1; return calls == 2 } }
    }
    let (kit, handle) = try await openEstate(owner: "chest-rebin-run-error")
    let now = Date(timeIntervalSince1970: 1_700_000_100)
    let estate = try await kit.estate(for: handle)
    await kit.configureDutyLimits(DutyLimits(chestRebinBatch: 2), for: handle)
    for room in ["chest-alpha", "chest-beta"] {
        _ = try await estate.captureBatch((0..<500).map { index in
            CaptureFrame(content: "Chest failure fixture \(room) \(index)", channel: .typed, room: room,
                latticeAnchor: .udc("000"), addedBy: "test", embeddingModelID: "test-v1", wing: "Engineering")
        }, now: now.addingTimeInterval(-10))
    }
    try #require(try await kit.dutyDebt(.chestRebin, in: handle, now: now) == 2)
    try #require(try await kit.enqueueDuty(.chestRebin, in: handle, now: now))
    let owed = try #require(await kit.dutyCensusByHandle[handle]?.owedScopes[.chestRebin])
    try #require(owed.count == 2)
    let wing = "Engineering"
    let room = try #require(["chest-alpha", "chest-beta"].first {
        GeniusLocusKit.chestRebinScope(wing: wing, room: $0) == owed[0]
    })
    _ = try #require(await kit.anomalySweepOwedContainers(handle, now: now))
    try #require(try await kit.dutyDebt(.chestRebin, in: handle, now: now) == 2)
    let before = await kit.anomalySweepOwedByHandle[handle]?.containers.filter { $0.wing == wing && $0.room == room } ?? []
    let storage = try #require(await kit.storages[handle])
    let probe = Probe()
    await ForegroundGate.$dutyCountProbe.withValue({
        guard probe.isSecond() else { return }
        let done = DispatchSemaphore(value: 0)
        Task.detached {
            defer { done.signal() }
            try? await dropStoredTable("drawers", on: storage)
        }
        done.wait()
    }) {
        await #expect(throws: StorageError.invalidQuery(detail: "count: table drawers not found")) {
            try await kit.drainDuty(.chestRebin, in: handle, now: now)
        }
    }
    let census = try #require(await kit.dutyCensusByHandle[handle])
    let after = await kit.anomalySweepOwedByHandle[handle]?.containers.filter { $0.wing == wing && $0.room == room } ?? []
    #expect(probe.lock.withLock { probe.calls } == 2)
    #expect(census.owedScopes[.chestRebin] == owed)
    #expect(census.counts[.chestRebin] == 2)
    #expect(after == before)
    try await kit.close(handle)
}
#endif

@Test
func roomTopicsRunErrorLeavesTheEarlierRoomOwed() async throws {
    let (kit, handle) = try await openEstate(owner: "duty-room-topics-run-error")
    let now = Date(timeIntervalSince1970: 1_700_000_100)
    let filed = now.addingTimeInterval(-50)
    let corpus = try await attachedCorpus(kit, handle, models: [.deterministic])
    try await kit.registerCorpus(corpus, for: handle)
    let estate = try await kit.estate(for: handle)
    for (room, texts) in [
        ("model-room", ["Sanjay loves painting in Brazil and runs marathons in Rio.",
            "Priya reviewed the Geneva contract with Sarah.", "Maria manages the Falcon deployment in London."]),
        ("model-room-two", ["Tomas visited Berlin with Anna last spring.", "Kenji leads the Orion project in Tokyo.",
            "Lena audits the Atlas budget in Paris."]),
    ] {
        let drawers = try await kit.captureBatch(handle, texts.map { CaptureFrame(content: $0, channel: .typed,
            room: room, latticeAnchor: .udc("000"), addedBy: "model-phase", embeddingModelID: "deterministic",
            wing: "Engineering") }, now: filed)
        for drawer in drawers { try await corpus.indexContent(id: drawer.id, now: filed) }
        _ = try await estate.rebinRoom(wing: "Engineering", room: room, now: filed)
    }
    try #require(try await kit.dutyDebt(.roomTopics, in: handle, now: now) == 2)
    try #require(try await kit.enqueueDuty(.roomTopics, in: handle, now: now))
    let owed = try #require(await kit.dutyCensusByHandle[handle]?.owedScopes[.roomTopics])
    try #require(try await kit.rebuildRoomTopics(handle, roomID: owed[0], now: now).completed)
    _ = try await estate.nodeStore.tombstoneNode(id: try #require(UUID(uuidString: owed[1])), now: now)

    let failed = (try? await kit.drainDuty(.roomTopics, in: handle, now: now)) == nil
    let census = try #require(await kit.dutyCensusByHandle[handle])

    for (name, holds) in [
        ("the run error fails the drain", failed),
        ("both rooms stay owed", census.owedScopes[.roomTopics] == owed),
        ("the count still holds both rooms", census.counts[.roomTopics] == 2),
    ] { #expect(holds, "\(name)") }
    try await kit.close(handle)
}
