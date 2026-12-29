import Foundation
import SubstrateTypes
import Testing
@testable import LocusKit

extension CaptureNowTests {
    @Test("reanchor stamps the move and new room with the caller's instant")
    func reanchorUsesCallerNow() async throws {
        let estate = try await inMemoryEstate()
        let drawer = try await estate.capture(captureFrame("move"), now: captureNowCaller)
        try await estate.reanchor(rowID: drawer.id, toRoom: "moved-room", now: captureNowLater)
        let events = try await estate.auditEventsForRow(try #require(UUID(uuidString: drawer.id)))
        #expect(events.count == 2)
        #expect(try #require(events.last).hlc.physicalTime == 4_102_444_800_000)
        let nodes = try await nodeCreatedAt(estate, wing: "CaptureNow Wing", room: "moved-room")
        #expect(nodes.room == captureNowLater)
    }

    @Test("recall stamps its trace row with the caller's instant")
    func recallUsesCallerNow() async throws {
        let estate = try await inMemoryEstate()
        let drawer = try await estate.capture(captureFrame("recall"), now: captureNowCaller)
        let frame = RecallFrame(filterChain: [.currentlyBelieve, .unconfirmed],
                                hydrationLevel: .bitmapOnly, traceLimit: 1)
        let stream = await estate.recall(frame, now: captureNowLater)
        for await _ in stream { }
        let traces = try await estate.store.recallTraceSince(captureNowAuthored)
        #expect(traces.count == 1)
        let trace = try #require(traces.first)
        #expect(trace.target == drawer.id)
        #expect(trace.recalledAt == captureNowLater)
    }

    @Test("withdraw stamps its state-change audit with the caller's instant")
    func withdrawUsesCallerNow() async throws {
        let estate = try await inMemoryEstate()
        let drawer = try await estate.capture(captureFrame("withdraw"), now: captureNowCaller)
        try await estate.withdraw(rowID: drawer.id, reason: "test", now: captureNowLater)
        let events = try await estate.auditEventsForRow(try #require(UUID(uuidString: drawer.id)))
        #expect(events.count == 2)
        #expect(try #require(events.last).hlc.physicalTime == 4_102_444_800_000)
    }

    @Test("each mutation stamps its audit with the caller's instant",
          arguments: ["confirm", "reject", "contest", "resolve", "accept", "supersede", "revive",
                      "correctSensitivity", "correctTrust", "correctExportability", "setSubject"])
    func mutateUsesCallerNow(_ operation: String) async throws {
        let estate = try await inMemoryEstate()
        let drawer = try await estate.capture(captureFrame("mutation"), now: captureNowCaller)
        let kind: MutationKind
        switch operation {
        case "confirm": kind = .confirm
        case "reject":
            try await estate.mutate(rowID: drawer.id, kind: .contest, now: captureNowCaller)
            kind = .reject
        case "contest": kind = .contest
        case "resolve":
            try await estate.mutate(rowID: drawer.id, kind: .contest, now: captureNowCaller)
            kind = .resolve
        case "accept":
            try await estate.mutate(rowID: drawer.id, kind: .correctTrust(.canonical), now: captureNowCaller)
            kind = .accept
        case "supersede": kind = .supersede
        case "revive":
            try await estate.withdraw(rowID: drawer.id, now: captureNowCaller)
            kind = .revive
        case "correctSensitivity": kind = .correctSensitivity(.elevated)
        case "correctTrust": kind = .correctTrust(.derived)
        case "correctExportability": kind = .correctExportability(.public_)
        case "setSubject": kind = .setSubject("A subject")
        default:
            Issue.record("Unknown mutation: \(operation)")
            return
        }
        let rowID = try #require(UUID(uuidString: drawer.id))
        let before = try await estate.auditEventsForRow(rowID).count
        try await estate.mutate(rowID: drawer.id, kind: kind, now: captureNowLater)
        let events = try await estate.auditEventsForRow(rowID)
        #expect(events.count == before + 1)
        let event = try #require(events.last)
        #expect(event.hlc.physicalTime == 4_102_444_800_000)
        if operation == "setSubject" {
            #expect(event.verb == "setSubject")
        }
    }

    @Test("dataset capture stamps its drawer and nodes with the caller's instant")
    func captureDatasetHandleUsesCallerNow() async throws {
        let estate = try await inMemoryEstate()
        let drawer = try await estate.captureDatasetHandle(
            datasetId: UUID(), columns: [], rowCount: 0, sourceDescription: "test",
            wing: "Dataset Wing", room: "dataset-room", addedBy: "test",
            latticeAnchor: LatticeAnchor(udcCode: "004"), now: captureNowCaller)
        let stored = try await storedDrawer(estate, drawer.id)
        #expect(stored.filedAt == captureNowCaller)
        #expect(stored.eventTime == captureNowCaller)
        let nodes = try await nodeCreatedAt(estate, wing: "Dataset Wing", room: "dataset-room")
        #expect(nodes.wing == captureNowCaller)
        #expect(nodes.room == captureNowCaller)
    }
}
