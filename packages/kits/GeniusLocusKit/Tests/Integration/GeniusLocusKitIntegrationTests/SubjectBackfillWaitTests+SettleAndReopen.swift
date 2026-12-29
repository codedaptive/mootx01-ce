import Foundation
import Testing
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

// SubjectBackfillWaitTests: a sweep past the wait with no debt, a refused drawer, and a wait across
// close and reopen.

extension SubjectBackfillWaitTests {

    @Test("a subject backfill sweep refuses a closed handle")
    func closedHandleRefusesSubjectBackfillSweep() async throws {
        let (kit, handle, _, _, _) = try await openEstate()
        try await kit.close(handle)
        await #expect(throws: GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)) {
            _ = try await kit.subjectBackfillSweep(handle, now: Self.now)
        }
        #expect(await kit.dutyCensusByHandle[handle] == nil)
    }

    @Test func aSweepPastTheWaitClearsTheBlockedReasonEvenWithNoDebt() async throws {
        let (kit, handle, estate, _, _) = try await openEstate()
        try await seedDebt(kit, handle)
        let producer = CountingSubjectProducer(.failure(.unavailable(reason: "rate limited")))
        try await kit.registerSubjectProducer(producer, for: handle)
        await #expect(throws: SubjectProducerError.unavailable(reason: "rate limited")) {
            try await kit.subjectBackfillSweep(handle, now: Self.now)
        }
        let blocked = try await kit.drainStatuses(handle, now: Self.now).first { $0.name == DrainStatus.subjectBackfillName }
        #expect(blocked?.detail == "pipeline: wait-v1, refused: 0; blocked reason: rate limited")
        let drawer = try #require(try await estate.allDrawers().first)
        _ = try await estate.setSubjectRepresentation(drawerId: drawer.id, subject: "A debt row awaiting a subject.",
                                                       pipelineVersion: "ai-v1", at: Self.now)
        let report = try await kit.subjectBackfillSweep(handle, now: Self.now.addingTimeInterval(300))
        #expect(report.written == 0 && report.refused == 0 && report.skippedInadmissible == 0)
        #expect(report.remainingDebt == 0)
        #expect(await producer.callCount() == 1)
        let cleared = try await kit.drainStatuses(handle, now: Self.now.addingTimeInterval(300)).first { $0.name == DrainStatus.subjectBackfillName }
        #expect(cleared?.detail == "pipeline: wait-v1, refused: 0")
        try await kit.close(handle)
    }

    @Test func aRefusedDrawerLowersRemainingDebtAndIsNotAskedAgain() async throws {
        let (kit, handle, estate, _, _) = try await openEstate()
        try await seedDebt(kit, handle)
        let producer = CountingSubjectProducer(.failure(.refused(reason: "guardrail")))
        try await kit.registerSubjectProducer(producer, for: handle)
        let first = try await kit.subjectBackfillSweep(handle, now: Self.now)
        #expect(first.refused == 1)
        #expect(first.remainingDebt == 0)
        #expect(try await estate.countSubjectRefused(pipelineVersion: "wait-v1") == 1)
        let second = try await kit.subjectBackfillSweep(handle, now: Self.now.addingTimeInterval(1))
        #expect(second.refused == 0)
        #expect(second.remainingDebt == 0)
        #expect(await producer.callCount() == 1)
        try await kit.close(handle)
    }

    @Test func aWaitDoesNotSurviveCloseAndReopen() async throws {
        let (kit, handle, _, storage, creds) = try await openEstate()
        try await seedDebt(kit, handle)
        let producer = CountingSubjectProducer(.failure(.unavailable(reason: "rate limited")))
        try await kit.registerSubjectProducer(producer, for: handle)
        await #expect(throws: SubjectProducerError.unavailable(reason: "rate limited")) {
            try await kit.subjectBackfillSweep(handle, now: Self.now)
        }
        try await kit.close(handle)
        let reopened = try await kit.open(storage: storage, owner: creds, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Self.now)
        try await kit.registerSubjectProducer(producer, for: reopened)
        await #expect(throws: SubjectProducerError.unavailable(reason: "rate limited")) {
            try await kit.subjectBackfillSweep(reopened, now: Self.now.addingTimeInterval(1))
        }
        #expect(await producer.callCount() == 2)
        try await kit.close(reopened)
    }
}
