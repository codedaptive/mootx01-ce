import Foundation
import Testing
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

// SubjectBackfillWaitTests: the unavailable-producer wait and its blocked-reason lane detail. The rest
// is in SubjectBackfillWaitTests+SettleAndReopen.swift; the counting producer and estate helpers are in
// SubjectBackfillWaitTestsSupport.swift.

@Suite("Subject backfill lane wait", .serialized)
struct SubjectBackfillWaitTests {

    #if canImport(FoundationModels)
    @Test(.enabled(if: miniLLMRuntimeAvailable, "requires FoundationModels"))
    func aModelDeadlineRecordsAWaitWithoutRefusingDebt() async throws {
        guard #available(macOS 26.0, iOS 26.0, *) else {
            try Test.cancel("requires macOS 26 or iOS 26")
        }
        let (kit, handle, estate, _, _) = try await openEstate()
        try await seedDebt(kit, handle)
        let session = NeverAnsweringSubjectSession()
        let producer = MiniLLMSubjectProducer(
            deadline: .milliseconds(50),
            makeSession: { session },
            schedule: SubjectRespondDeadline.dispatchSchedule)
        try await kit.registerSubjectProducer(producer, for: handle)
        do {
            _ = try await kit.subjectBackfillSweep(handle, now: Self.now)
            Issue.record("Expected an unavailable error")
        } catch SubjectProducerError.unavailable {
        } catch {
            Issue.record("Expected an unavailable error, got \(error)")
        }
        #expect(try await estate.countSubjectDebt(includingPipelines: [], refusedBy: DrawerStore.subjectPipelineMiniLLMV1) == 1)
        #expect(try await estate.countSubjectRefused(pipelineVersion: DrawerStore.subjectPipelineMiniLLMV1) == 0)
        let report = try await kit.subjectBackfillSweep(handle, now: Self.now.addingTimeInterval(299))
        #expect(report.written == 0)
        #expect(report.refused == 0)
        #expect(report.skippedInadmissible == 0)
        #expect(report.remainingDebt == 1)
        #expect(await session.callCount() == 1)
        try await kit.close(handle)
    }
    #endif

    @Test func aRateLimitedProducerWaitsFiveMinutesBeforeItIsAskedAgain() async throws {
        let (kit, handle, estate, _, _) = try await openEstate()
        try await seedDebt(kit, handle)
        let producer = CountingSubjectProducer(.failure(.unavailable(reason: "rate limited")))
        try await kit.registerSubjectProducer(producer, for: handle)
        await #expect(throws: SubjectProducerError.unavailable(reason: "rate limited")) {
            try await kit.subjectBackfillSweep(handle, now: Self.now)
        }
        #expect(try await estate.countSubjectDebt(includingPipelines: [], refusedBy: "wait-v1") == 1)
        #expect(try await estate.countSubjectRefused(pipelineVersion: "wait-v1") == 0)
        do {
            let report = try await kit.subjectBackfillSweep(handle, now: Self.now.addingTimeInterval(299))
            #expect(report.written == 0)
            #expect(report.refused == 0)
            #expect(report.skippedInadmissible == 0)
            #expect(report.remainingDebt == 1)
        } catch {
            Issue.record("A sweep during the wait must return a zero report, not throw: \(error)")
        }
        #expect(await producer.callCount() == 1)
        await #expect(throws: SubjectProducerError.unavailable(reason: "rate limited")) {
            try await kit.subjectBackfillSweep(handle, now: Self.now.addingTimeInterval(300))
        }
        #expect(await producer.callCount() == 2)
        try await kit.close(handle)
    }

    @Test func theLaneShowsTheBlockedReasonWhileWaiting() async throws {
        let (kit, handle, _, _, _) = try await openEstate()
        try await seedDebt(kit, handle)
        let unavailable = CountingSubjectProducer(.failure(.unavailable(reason: "rate limited")))
        try await kit.registerSubjectProducer(unavailable, for: handle)
        await #expect(throws: SubjectProducerError.unavailable(reason: "rate limited")) {
            try await kit.subjectBackfillSweep(handle, now: Self.now)
        }
        let blocked = try await kit.drainStatuses(handle, now: Self.now).first { $0.name == DrainStatus.subjectBackfillName }
        #expect(blocked?.detail == "pipeline: wait-v1, refused: 0; blocked reason: rate limited")
        let healthy = CountingSubjectProducer(.success("A debt row awaiting a subject."))
        try await kit.registerSubjectProducer(healthy, for: handle)
        let stillBlocked = try await kit.drainStatuses(handle, now: Self.now).first { $0.name == DrainStatus.subjectBackfillName }
        #expect(stillBlocked?.detail == "pipeline: wait-v1, refused: 0; blocked reason: rate limited")
        let report = try await kit.subjectBackfillSweep(handle, now: Self.now.addingTimeInterval(300))
        #expect(report.written == 1)
        #expect(report.remainingDebt == 0)
        #expect(await healthy.callCount() == 1)
        let cleared = try await kit.drainStatuses(handle, now: Self.now.addingTimeInterval(300)).first { $0.name == DrainStatus.subjectBackfillName }
        #expect(cleared?.detail == "pipeline: wait-v1, refused: 0")
        try await kit.close(handle)
    }

}
