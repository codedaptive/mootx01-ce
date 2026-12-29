import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import GeniusLocusKit

private actor RecordingInadmissibleProducer: SubjectProducer {
    let pipelineVersion = "bad-v1"
    private(set) var asked: [String] = []

    func subject(forContent content: String) async throws -> String {
        asked.append(content)
        return "This is a note about the row."
    }
}

@Suite("Subject backfill inadmissible answers", .serialized)
struct SubjectBackfillInadmissibleTests {
    private static let captureNow = Date(timeIntervalSince1970: 1_699_000_000)
    private static let sweepNow = Date(timeIntervalSince1970: 1_700_000_001)

    private func openEstate(owner: String) async throws -> (GeniusLocusKit, EstateHandle, LocusKit.Estate) {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let creds = OwnerCredentials(ownerIdentifier: owner)
        _ = try await LocusKit.Estate.create(storage: storage, owner: creds, now: Self.captureNow)
        let handle = try await kit.open(storage: storage, owner: creds, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Self.captureNow)
        return (kit, handle, try await kit.estate(for: handle))
    }

    private func seedDebt(_ kit: GeniusLocusKit, _ handle: EstateHandle) async throws {
        for i in 1...3 {
            let frame = CaptureFrame(
                content: "Debt row number \(i) awaiting a subject.", channel: .typed,
                room: "backfill-tests", latticeAnchor: LatticeAnchor(udcCode: "000"),
                addedBy: "subject-backfill-tests", embeddingModelID: "test-model-v1")
            _ = try await kit.capture(handle, frame, now: Self.captureNow.addingTimeInterval(TimeInterval(i)))
        }
    }

    @Test func inadmissibleAnswerSettlesAndTheNextSweepAsksTheThird() async throws {
        let (kit, handle, estate) = try await openEstate(owner: "inadmissible-next")
        defer { Task { try? await kit.close(handle) } }
        try await seedDebt(kit, handle)
        let producer = RecordingInadmissibleProducer()
        try await kit.registerSubjectProducer(producer, for: handle)

        let first = try await kit.subjectBackfillSweep(handle, batchLimit: 2, now: Self.sweepNow)
        #expect(await producer.asked == ["Debt row number 1 awaiting a subject.", "Debt row number 2 awaiting a subject."])
        #expect(first.written == 0)
        #expect(first.refused == 2)
        #expect(first.skippedInadmissible == 0)
        #expect(first.remainingDebt == 1)
        let drawers = try await estate.allDrawers()
        for content in ["Debt row number 1 awaiting a subject.", "Debt row number 2 awaiting a subject."] {
            let drawer = try #require(drawers.first { $0.content == content })
            #expect(drawer.subjectPipelineVersion == DrawerStore.subjectRefusedMarker(for: "bad-v1"))
            #expect(drawer.subject == nil)
            let trail = try await kit.auditTrail(in: handle, rowID: drawer.id)
            #expect(trail.last?.verb == "subjectRefused")
            #expect(trail.last?.reason == "inadmissible: narrativeFrame(\"this is a \")")
        }

        let second = try await kit.subjectBackfillSweep(handle, batchLimit: 2, now: Self.sweepNow.addingTimeInterval(1))
        #expect(await producer.asked == ["Debt row number 1 awaiting a subject.", "Debt row number 2 awaiting a subject.", "Debt row number 3 awaiting a subject."])
        #expect(second.refused == 1)
        #expect(second.remainingDebt == 0)
    }

    @Test func drainReportCountsSubjectRefusalsAndSkips() async throws {
        let (kit, handle, _) = try await openEstate(owner: "inadmissible-duty")
        defer { Task { try? await kit.close(handle) } }
        try await seedDebt(kit, handle)
        try await kit.registerSubjectProducer(RecordingInadmissibleProducer(), for: handle)
        await kit.configureDutyLimits(DutyLimits(subjectBackfillBatch: 2), for: handle)
        try #require(try await kit.enqueueDuty(.subjectBackfill, in: handle, now: Self.sweepNow))

        let report = try await kit.drainDuty(.subjectBackfill, in: handle, now: Self.sweepNow)
        #expect(report.refused == 2)
        #expect(report.skippedInadmissible == 0)
        #expect(report.unitsPaid == 0)
        #expect(report.jobsRun >= 1)
        #expect(report.remainingDebt == 1)
    }
}
