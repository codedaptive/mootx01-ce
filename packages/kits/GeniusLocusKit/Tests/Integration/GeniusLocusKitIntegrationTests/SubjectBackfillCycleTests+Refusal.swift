import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@_spi(Testing) @testable import GeniusLocusKit

// SubjectBackfillCycleTests: producers that refuse, are unavailable or answer outside the register,
// and the sweeps that settle or stop on them.

extension SubjectBackfillCycleTests {

    @Test func aRefusalMarksTheDrawerAndTheSweepMovesOn() async throws {
        let (kit, handle, estate) = try await openEstate(owner: "refusal")
        try await seedDebt(kit, handle, count: 4)
        for i in 1...2 {
            let frame = CaptureFrame(
                content: "REFUSE row \(i) the model will not summarise.",
                channel: .typed, room: "backfill-tests",
                latticeAnchor: LatticeAnchor(udcCode: "000"),
                addedBy: "subject-backfill-tests", embeddingModelID: "test-model-v1")
            _ = try await kit.capture(handle, frame, now: Self.captureNow.addingTimeInterval(TimeInterval(4 + i)))
        }
        try await kit.registerSubjectProducer(RefusingProducer(), for: handle)
        let report = try await kit.subjectBackfillSweep(handle, now: Date(timeIntervalSince1970: 1_700_000_001))
        #expect(report.written == 4)
        #expect(report.refused == 2)
        #expect(report.remainingDebt == 0, "refused rows left the lane")
        let marker = DrawerStore.subjectRefusedMarker(for: "refusing-v1")
        var refusedRows = 0
        for d in try await estate.allDrawers() {
            if d.content.contains("REFUSE") {
                #expect(d.subject == nil, "a refusal stores no subject")
                #expect(d.subjectPipelineVersion == marker)
                let trail = try await kit.auditTrail(in: handle, rowID: d.id)
                #expect(trail.last?.verb == "subjectRefused", "one sealed custody event per refusal")
                #expect(trail.last?.reason == "guardrail")
                refusedRows += 1
            } else {
                #expect(d.subject != nil)
            }
        }
        #expect(refusedRows == 2)
        #expect(try await estate.countSubjectRefused(pipelineVersion: "refusing-v1") == 2)
        // The duty census counts the sweep's own debt, so the drain does not stop on refused rows
        // (refused rows are not counted as remaining subject debt).
        #expect(try #require(await kit.countDutyDebt(.subjectBackfill, in: handle, now: Date())) == 0)
        // Another producer still sees those two rows as debt.
        #expect(try await estate.countSubjectDebt(includingPipelines: [], refusedBy: "other-v1") == 2)
        // The lane reports the refusals and the second sweep enumerates none of them.
        let lane = try await kit.drainStatuses(handle, now: Date(timeIntervalSince1970: 1_700_000_001)).first { $0.name == DrainStatus.subjectBackfillName }
        #expect(lane?.pending == 0)
        #expect(lane?.detail == "pipeline: refusing-v1, refused: 2")
        let again = try await kit.subjectBackfillSweep(handle, now: Date(timeIntervalSince1970: 1_700_000_002))
        #expect(again.written == 0 && again.refused == 0)
    }

    @Test func anUnavailableProducerStopsTheSweepAndMarksNothing() async throws {
        let (kit, handle, estate) = try await openEstate(owner: "unavailable")
        try await seedDebt(kit, handle, count: 3)
        try await kit.registerSubjectProducer(UnavailableProducer(), for: handle)
        await #expect(throws: SubjectProducerError.self) {
            try await kit.subjectBackfillSweep(handle, now: Date(timeIntervalSince1970: 1_700_000_001))
        }
        #expect(try await estate.countSubjectDebt(includingPipelines: [], refusedBy: "unavailable-v1") == 3, "pending unchanged")
        #expect(try await estate.countSubjectRefused(pipelineVersion: "unavailable-v1") == 0)
    }

    @Test func inadmissibleProducerOutputSettlesTheDrawerNeverStored() async throws {
        let (kit, handle, estate) = try await openEstate(owner: "inadmissible")
        defer { Task { try? await kit.close(handle) } }
        try await seedDebt(kit, handle, count: 2)
        try await kit.registerSubjectProducer(InadmissibleProducer(), for: handle)
        let report = try await kit.subjectBackfillSweep(handle, now: Date())
        #expect(report.written == 0)
        #expect(report.refused == 2)
        #expect(report.skippedInadmissible == 0)
        #expect(report.remainingDebt == 0)
        let drawers = try await estate.allDrawers()
        #expect(drawers.count == 2)
        #expect(!drawers.contains { $0.subjectPipelineVersion == "bad-v1" },
                "inadmissible output must never be stored")
        let marker = DrawerStore.subjectRefusedMarker(for: "bad-v1")
        for drawer in drawers {
            #expect(drawer.subjectPipelineVersion == marker)
            #expect(drawer.subject == nil)
        }
    }
}
