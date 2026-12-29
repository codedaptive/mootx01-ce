import CorpusKit
import Foundation
import GeniusLocusKitTestSupport
import LocusKit
import QueueKit
import Testing
@testable import GeniusLocusKit

@Suite("Duty drains yield to foreground calls", .scratchDirectory)
struct DutyYieldsToForegroundTests {
    @Test("a foreground arrival stops the span batch before its write")
    func spanBatchYieldsBeforeItsWrite() async throws {
        let now = Date(timeIntervalSince1970: 1_800_000_000)
        let (kit, handle) = try await openDrainEstate(TestScratch.directory, drawers: 1, now: now)
        let estate = try await kit.estate(for: handle)
        for drawer in try await estate.spanIndexDebtBatch(limit: 100) {
            _ = try await estate.setSpanIndexed(drawerId: drawer.id, now: now)
        }
        let content = Array(repeating: "harbour", count: 1050).joined(separator: " ")
        let frames = (0..<3).map { index in
            CaptureFrame(content: "\(content) \(index)", channel: .typed, room: "room-0",
                latticeAnchor: .udc("000"), addedBy: "drain", embeddingModelID: "deterministic",
                sensitivity: .normal, wing: "bench")
        }
        _ = try await kit.captureBatch(handle, frames, now: now)
        let encoder = ForegroundArrivalSpanEncoder(gate: kit.foregroundGate)
        await kit.setEncoderComputeUnits(EncoderComputeUnits(compute: .gpu, bulk: .gpu))
        await kit.registerSpanEncoder(encoder, for: handle)
        try await kit.provisionEncoderBatch(8, for: handle)
        #expect(try await estate.countSpanIndexDebt() == 3)
        #expect(try await kit.enqueueDuty(.spanEncode, in: handle, now: now))

        let first = try await kit.drainDuty(.spanEncode, in: handle, now: now)
        #expect(await encoder.calls == 1)
        #expect(first.jobsRun == 1)
        #expect(first.unitsPaid == 0)
        let (queue, _) = try await kit.ensureDreamingQueue(for: handle)
        #expect(try await queue.pendingCount(stream: DutyKind.spanEncode.streamID) == 1)
        #expect(try await estate.countSpanIndexDebt() == 3)

        kit.foregroundGate.leave()
        _ = try await kit.drainDuty(.spanEncode, in: handle, now: now)
        #expect(try await estate.countSpanIndexDebt() == 0)
        try await kit.close(handle)
    }

    @Test("a busy gate leaves the job pending; after leave the next drain pays it")
    func drainYieldsWhileTheGateIsBusy() async throws {
        let now = Date(timeIntervalSince1970: 1_800_000_000)
        let (kit, handle) = try await openDrainEstate(TestScratch.directory, drawers: 3, now: now)
        #expect(try await kit.enqueueDuty(.spanEncode, in: handle, now: now))
        let (queue, _) = try await kit.ensureDreamingQueue(for: handle)

        kit.foregroundGate.enter()
        let yielded = try await kit.drainDuty(.spanEncode, in: handle, now: now)
        #expect([yielded.jobsRun, yielded.unitsPaid] == [0, 0] as [Int])
        #expect(yielded.leaseHeld == false)
        #expect(try await queue.pendingCount(stream: DutyKind.spanEncode.streamID) == 1)

        kit.foregroundGate.leave()
        let paid = try await kit.drainDuty(.spanEncode, in: handle, now: now)
        #expect(paid.jobsRun == 1)
        #expect(paid.unitsPaid >= 3)
        try await kit.close(handle)
    }
}
