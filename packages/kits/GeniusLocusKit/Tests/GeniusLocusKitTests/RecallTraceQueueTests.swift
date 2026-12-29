import Foundation
import Testing
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import QueueKit
@testable import GeniusLocusKit

@Suite("Recall trace queue")
struct RecallTraceQueueTests {
    @Test(arguments: [1, 2])
    func recallEnqueuesTraceBeforeReply(drawerCount: Int) async throws {
        let (kit, handle) = try await openInMemoryEstate(ownerIdentifier: "trace-queue")
        _ = try await captureDrawers(count: drawerCount, kit: kit, handle: handle)
        let now = dreamingCaptureNow.addingTimeInterval(3_600)
        let request = externalRecallRequest(limit: drawerCount)
        let reply = try await kit.recall(handle, request, now: now)
        #expect(reply.hits.count == drawerCount)
        let estate = try await kit.estate(for: handle)
        #expect(try await estate.countRecallTraces() == 0)
        let queue = try #require(await kit.dreamingQueues[handle])
        #expect(try await queue.pendingCount(stream: StreamID(rawValue: "recall-trace")) == 1)
        #expect(try await queue.pendingCount(stream: StreamID(rawValue: "dreaming")) == (drawerCount == 1 ? 0 : 1))
        let jobs = try await queue.drain(stream: StreamID(rawValue: "recall-trace"), limit: 1)
        let job = try #require(jobs.first?.job)
        let payload = try JSONDecoder().decode(RecallTraceJob.self, from: job.payload)
        let rows = payload.items()
        #expect(rows.count == drawerCount)
        #expect(Set(rows.map(\.id)).count == drawerCount)
        let expected = zip(rows, reply.hits).map { row, hit in
            RecallTraceItem(id: row.id, target: hit.id, recalledAt: now,
                            score: Double(hit.score.final), operationalBitmap: 0,
                            door: request.door, composition: "locusOnly/raw",
                            laneRanks: RecallTraceItem.packLaneRanks(reply.laneRanks[hit.id] ?? [:]))
        }
        #expect(rows == expected)
    }

    @Test(arguments: ["internal", "empty", "frozen"])
    func recallSkipsTraceEnqueue(caseName: String) async throws {
        let now = dreamingCaptureNow.addingTimeInterval(3_600)
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let owner = OwnerCredentials(ownerIdentifier: "trace-skip")
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let kit = GeniusLocusKit()
        var handle = try await kit.open(storage: storage, owner: owner, now: now)
        if caseName != "empty" {
            _ = try await captureDrawers(count: 1, kit: kit, handle: handle)
        }
        if caseName == "frozen" {
            try await kit.close(handle)
            handle = try await kit.open(storage: storage, owner: owner, frozen: true, now: now)
        }
        let request = GLKRecallRequest(
            frame: RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .structured, limit: 1),
            mode: .locusOnly, scoring: .raw, limit: 1, fallback: .failClosed,
            origin: caseName == "internal" ? .internal : .external)
        let reply = try await kit.recall(handle, request, now: now)
        #expect(reply.hits.count == (caseName == "empty" ? 0 : 1))
        #expect(await kit.pendingRecallTraceJobs(handle) == 0)
        let estate = try await kit.estate(for: handle)
        #expect(try await estate.countRecallTraces() == 0)
    }

    @Test(arguments: [false, true])
    func recallReportsOnlyTraceEnqueueFailure(injectFailure: Bool) async throws {
        let (kit, handle) = try await openInMemoryEstate(ownerIdentifier: "trace-failure")
        _ = try await captureDrawers(count: 1, kit: kit, handle: handle)
        let now = dreamingCaptureNow.addingTimeInterval(3_600)
        let request = externalRecallRequest(limit: 1)
        let baseline = try await kit.recall(handle, request, now: now)
        if injectFailure {
            await kit._inject(recallTraceEnqueueError: NSError(domain: "trace-test", code: 1))
        }
        let reply = try await kit.recall(handle, request, now: now)
        #expect(reply.hits.map(\.id) == baseline.hits.map(\.id))
        #expect(reply.hits.map(\.score.final) == baseline.hits.map(\.score.final))
        #expect(reply.degradedStages.contains("recall.trace_write_failed") == injectFailure)
    }

    @Test(arguments: ["mark", "tournament", "prune", "recent", "count", "consolidation"])
    func readersDrainBeforeReading(reader: String) async throws {
        let (kit, handle) = try await openInMemoryEstate(ownerIdentifier: "trace-reader")
        _ = try await captureDrawers(count: 2, kit: kit, handle: handle)
        let now = dreamingCaptureNow.addingTimeInterval(3_600)
        let reply = try await kit.recall(handle, externalRecallRequest(limit: 2), now: now)
        #expect(reply.hits.count == 2)
        #expect(await kit.pendingRecallTraceJobs(handle) == 1)
        switch reader {
        case "mark":
            let target = try #require(reply.hits.first?.id)
            #expect(try await kit.markRecallUsed(handle, target: target, now: now) == 1)
        case "tournament":
            try await EstateFormatStore(storage: kit.openStorage(handle)).stamp(.current, now: now)
            let report = try await kit.endOfDayTournament(handle, now: now)
            #expect(report.contests == 1)
            #expect(report.ratedDrawers == 2)
        case "prune":
            #expect(try await kit.pruneRecallTraces(in: handle, olderThan: now.addingTimeInterval(1)) == 2)
        case "recent":
            let rows = try await kit.recentRecallTraces(in: handle, since: now, now: now)
            #expect(Set(rows.map(\.target)) == Set(reply.hits.map(\.id)))
        case "count":
            #expect(try await kit.countRecallTraces(handle) == 2)
        case "consolidation":
            _ = try await kit.consolidationSweepReport(
                handle: handle, distillFn: GeniusLocusKit.defaultDistillFn, now: now)
        default:
            Issue.record("Unexpected reader")
        }
        #expect(await kit.pendingRecallTraceJobs(handle) == 0)
    }
}
