import Foundation
import Testing
import PersistenceKit
import QueueKit
@testable import GeniusLocusKit

extension RecallTraceQueueTests {
    @Test(arguments: ["batch", "gate", "ack-loss", "insert-error"])
    func writeQueuedRecallTraces(caseName: String) async throws {
        let (kit, handle) = try await openInMemoryEstate(ownerIdentifier: "trace-writer")
        _ = try await captureDrawers(count: 1, kit: kit, handle: handle)
        let now = dreamingCaptureNow.addingTimeInterval(3_600)
        var target = ""
        for _ in 0..<9 {
            let reply = try await kit.recall(handle, externalRecallRequest(limit: 1), now: now)
            #expect(reply.hits.count == 1)
            target = try #require(reply.hits.first?.id)
        }
        #expect(await kit.pendingRecallTraceJobs(handle) == 9)
        if caseName == "gate" { kit.foregroundGate.enter() }
        if caseName == "ack-loss" { await kit._injectRecallTraceAckLoss() }
        if caseName == "insert-error" {
            await kit._inject(recallTraceInsertError: NSError(domain: "trace-test", code: 1))
        }
        let report = try await kit.writeQueuedRecallTraces(handle, now: now)
        if caseName == "gate" { kit.foregroundGate.leave() }
        let estate = try await kit.estate(for: handle)
        switch caseName {
        case "batch":
            #expect(report.transactions == 2)
            #expect(report.jobsWritten == 9)
            #expect(report.rowsWritten == 9)
            #expect(await kit.pendingRecallTraceJobs(handle) == 0)
        case "gate":
            #expect(report.gaveWay)
            #expect(report.jobsWritten == 0)
            #expect(try await estate.countRecallTraces() == 0)
            #expect(await kit.pendingRecallTraceJobs(handle) == 9)
            return
        case "ack-loss":
            _ = try await kit.writeQueuedRecallTraces(handle, now: now.addingTimeInterval(31))
            #expect(await kit.pendingRecallTraceJobs(handle) == 0)
        case "insert-error":
            #expect(report.jobsHeld == 9)
            #expect(report.jobsWritten == 0)
            #expect(try await estate.countRecallTraces() == 0)
            #expect(await kit.pendingRecallTraceJobs(handle) == 9)
            return
        default:
            Issue.record("Unexpected writer case")
        }
        let rows = try await estate.recentRecallTraces(since: now, now: now)
        #expect(rows.count == 9)
        #expect(Set(rows.map(\.id)).count == 9)
        #expect(rows.allSatisfy { $0.target == target && $0.recalledAt == now })
    }

    @Test
    func writeQueuedRecallTracesHoldsOnlyTheFailingRecall() async throws {
        let (kit, handle) = try await openInMemoryEstate(ownerIdentifier: "trace-one-held")
        _ = try await captureDrawers(count: 1, kit: kit, handle: handle)
        let now = dreamingCaptureNow.addingTimeInterval(3_600)
        let instants = (0..<8).map { now.addingTimeInterval(Double($0)) }
        for instant in instants {
            let reply = try await kit.recall(handle, externalRecallRequest(limit: 1), now: instant)
            #expect(reply.hits.count == 1)
        }
        #expect(await kit.pendingRecallTraceJobs(handle) == 8)
        let failing = instants[3]
        await kit._inject(
            recallTraceInsertError: NSError(domain: "trace-test", code: 1),
            recalledAtMillis: ISO8601.epochMilliseconds(from: failing))
        let report = try await kit.writeQueuedRecallTraces(handle, now: instants[7])
        #expect(report.jobsWritten == 7)
        #expect(report.jobsHeld == 1)
        #expect(await kit.pendingRecallTraceJobs(handle) == 1)
        let estate = try await kit.estate(for: handle)
        #expect(try await estate.countRecallTraces() == 7)
        let rows = try await estate.recentRecallTraces(since: now, now: instants[7])
        #expect(Set(rows.map(\.recalledAt)) == Set(instants).subtracting([failing]))
        let queue = try await kit.ensureDreamingQueue(for: handle).queue
        let jobs = try await queue.liveJobs(stream: StreamID(rawValue: RecallTraceJob.streamID))
        #expect(jobs.count == 1)
        let job = try JSONDecoder().decode(RecallTraceJob.self, from: #require(jobs.first).payload)
        #expect(job.recalledAtMillis == ISO8601.epochMilliseconds(from: failing))
    }

    @Test
    func writeQueuedRecallTracesBlocksNonISORecalledAt() async throws {
        struct InvalidPayload: Encodable {
            let target: String
            enum Key: String, CodingKey {
                case rows, recalled_at_millis, id, target, recalled_at, score, operational_bitmap, door, composition, lane_ranks
            }
            func encode(to encoder: any Encoder) throws {
                var payload = encoder.container(keyedBy: Key.self)
                try payload.encode(Int64(1_709_620_000_250), forKey: .recalled_at_millis)
                var rows = payload.nestedUnkeyedContainer(forKey: .rows)
                var row = rows.nestedContainer(keyedBy: Key.self)
                try row.encode("00000000-0000-4000-8000-000000000001", forKey: .id)
                try row.encode(target, forKey: .target)
                try row.encode("not-a-timestamp", forKey: .recalled_at)
                try row.encodeNil(forKey: .score)
                try row.encode(0, forKey: .operational_bitmap)
                try row.encodeNil(forKey: .door)
                try row.encodeNil(forKey: .composition)
                try row.encodeNil(forKey: .lane_ranks)
            }
        }
        let (kit, handle) = try await openInMemoryEstate(ownerIdentifier: "trace-invalid-date")
        let drawer = try #require(try await captureDrawers(count: 1, kit: kit, handle: handle).first)
        let now = try #require(ISO8601.date(from: "2024-03-05T06:26:40.250Z"))
        _ = await kit.sendRecallQueueJob(
            stream: RecallTraceJob.streamID, payload: InvalidPayload(target: drawer.id), handle: handle, now: now)
        #expect(await kit.pendingRecallTraceJobs(handle) == 1)
        let report = try await kit.writeQueuedRecallTraces(handle, now: now)
        #expect(report.jobsWritten == 0)
        #expect(report.jobsHeld == 0)
        #expect(await kit.pendingRecallTraceJobs(handle) == 0)
        let estate = try await kit.estate(for: handle)
        #expect(try await estate.countRecallTraces() == 0)
    }

    @Test
    func writeQueuedRecallTracesBacksOffAndResets() async throws {
        let (kit, handle) = try await openInMemoryEstate(ownerIdentifier: "trace-backoff")
        _ = try await captureDrawers(count: 1, kit: kit, handle: handle)
        let now = dreamingCaptureNow.addingTimeInterval(3_600)
        let reply = try await kit.recall(handle, externalRecallRequest(limit: 1), now: now)
        #expect(reply.hits.count == 1)
        await kit._inject(recallTraceInsertError: NSError(domain: "trace-test", code: 1))
        let failed = try await kit.writeQueuedRecallTraces(handle, now: now)
        #expect(failed.jobsWritten == 0)
        #expect(failed.jobsHeld == 1)
        let deferred = try await kit.writeQueuedRecallTraces(handle, now: now.addingTimeInterval(10))
        #expect(deferred.deferred)
        #expect(deferred.transactions == 0)
        #expect(await kit.pendingRecallTraceJobs(handle) == 1)
        let almostReady = try await kit.writeQueuedRecallTraces(handle, now: now.addingTimeInterval(59))
        #expect(almostReady.deferred)
        #expect(almostReady.transactions == 0)
        #expect(await kit.pendingRecallTraceJobs(handle) == 1)
        kit.foregroundGate.enter()
        let yielded = try await kit.writeQueuedRecallTraces(handle, now: now.addingTimeInterval(61))
        kit.foregroundGate.leave()
        #expect(yielded.gaveWay)
        #expect(!yielded.deferred)
        await kit._inject(recallTraceInsertError: nil)
        let written = try await kit.writeQueuedRecallTraces(handle, now: now.addingTimeInterval(61))
        #expect(!written.deferred)
        #expect(written.jobsWritten == 1)
        #expect(await kit.pendingRecallTraceJobs(handle) == 0)
        let empty = try await kit.writeQueuedRecallTraces(handle, now: now.addingTimeInterval(32))
        #expect(!empty.deferred)
        #expect(empty.jobsWritten == 0)
    }
}
