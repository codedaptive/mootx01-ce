import Foundation
import QueueKit
import SubstrateTypes
import Testing
@testable import VaultKit

private func refusalPump(backend: RecordingQueueBackend) -> PalacePump {
    PalacePump(
        client: MCPStdioClient(program: "unused", args: [], env: [:]),
        queue: QueueKit(backend: backend),
        now: { Date(timeIntervalSince1970: 1_700_000_000) },
        stampOrigin: HLCGenerator(nodeID: 1, lastPhysical: Int64.max, lastLogical: Int32.max - 1))
}

@Test func enqueueNotesStopsAtStampRefusal() async throws {
    let backend = RecordingQueueBackend()
    let pump = refusalPump(backend: backend)
    let notes = ["first", "refused", "later"].map {
        NoteIR(stableSourceKey: $0, body: [Block(text: "body")])
    }

    do {
        _ = try await pump.enqueue(notes: notes)
        Issue.record("Expected counter exhaustion")
    } catch PalacePumpError.counterExhausted(let error) {
        #expect(error == .counterExhausted)
    } catch {
        Issue.record("Unexpected error: \(error)")
    }

    // The checkpoint holds the one job stamped before the refusal.
    let jobs = await backend.jobs
    #expect(jobs.count == 1)
    let job = try #require(jobs.first)
    #expect(job.submittedAt == HLC(physicalTime: Int64.max, logicalCount: Int32.max, nodeID: 1))
    #expect(job.streamID.rawValue == "mootx01-mp-pump")
    #expect(try JSONDecoder().decode(PumpJobPayload.self, from: job.payload).sourceFile == "first")
}

@Test func enqueueItemsStopsAtStampRefusal() async throws {
    let backend = RecordingQueueBackend()
    let pump = refusalPump(backend: backend)
    let items = ["first", "refused", "later"].map {
        PalaceItem(noun: .drawer, sourceID: $0, body: "body",
                   nativeFields: ["wing": .string("w"), "room": .string("r")], envelopeFields: [:])
    }

    do {
        _ = try await pump.enqueueItems(items)
        Issue.record("Expected counter exhaustion")
    } catch PalacePumpError.counterExhausted(let error) {
        #expect(error == .counterExhausted)
    } catch {
        Issue.record("Unexpected error: \(error)")
    }

    // The checkpoint holds the one job stamped before the refusal.
    let jobs = await backend.jobs
    #expect(jobs.count == 1)
    let job = try #require(jobs.first)
    #expect(job.submittedAt == HLC(physicalTime: Int64.max, logicalCount: Int32.max, nodeID: 1))
    #expect(job.streamID.rawValue == "mootx01-mp-pump")
    #expect(try JSONDecoder().decode(PalaceItemJobPayload.self, from: job.payload).sourceID == "first")
}
