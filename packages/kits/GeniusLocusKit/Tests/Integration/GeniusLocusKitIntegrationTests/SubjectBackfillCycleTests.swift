// SubjectBackfillCycleTests.swift
//
// Verification for the subject-backfill rider seam. Everything
// pinned here is DETERMINISTIC — eligibility, ordering, batch bounds,
// validation, versioning, settled-skip, rider gating. Producer output
// text is never pinned (the stub is a test fixture, not a model claim).

import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@_spi(Testing) @testable import GeniusLocusKit

// The estate and debt helpers and the stub producers are in SubjectBackfillCycleTestsSupport.swift;
// refusal, tiered and over-length sweeps are in the SubjectBackfillCycleTests+*.swift files.

@Suite("Subject backfill cycle — rider seam", .serialized)
struct SubjectBackfillCycleTests {

    @Test func sweepRefusesWhileLaneIsDark() async throws {
        let (kit, handle, _) = try await openEstate(owner: "dark-lane")
        defer { Task { try? await kit.close(handle) } }
        try await seedDebt(kit, handle, count: 2)
        await #expect(throws: GeniusLocusKitError.self) {
            _ = try await kit.subjectBackfillSweep(handle, now: Date())
        }
        // And the drain lane does not render while dark (barrier safety).
        let drains = try await kit.drainStatuses(handle, now: Date())
        #expect(!drains.contains { $0.name == DrainStatus.subjectBackfillName },
                "subject_backfill lane must not render without a rider: \(drains)")
    }

    /// The fact_extraction lane is ALWAYS rendered (extractor or not) and its
    /// pending is the bit-28 row debt, so a caller settles an estate on
    /// product state: draining while drawers are owed, idle once none are.
    @Test func factExtractionLaneReportsRowDebtWithoutAnExtractor() async throws {
        let (kit, handle, estate) = try await openEstate(owner: "fact-debt")
        defer { Task { try? await kit.close(handle) } }
        try await kit.permitFactExtractionForTesting(for: handle, now: Self.captureNow)
        try await kit.provisionPreference(.factExtraction, .on, for: handle, now: Self.captureNow)

        // Empty estate: lane present, nothing owed, idle.
        let empty = try await kit.drainStatuses(handle, now: Self.captureNow)
        let emptyLane = try #require(empty.first { $0.name == DrainStatus.factExtractionName })
        #expect(emptyLane.pending == 0)
        #expect(!emptyLane.isDraining)

        // Two filed memories, no extractor registered: pending is the debt
        // count and the detail names the missing extractor.
        try await seedDebt(kit, handle, count: 2)
        #expect(try await estate.countFactExtractionDebt() == 2)
        let drains = try await kit.drainStatuses(handle, now: Self.captureNow.addingTimeInterval(2))
        let lane = try #require(drains.first { $0.name == DrainStatus.factExtractionName })
        #expect(lane.pending == 2, "pending must be the bit-28 row debt: \(drains)")
        #expect(lane.inFlight == 0)
        #expect(lane.isDraining)
        #expect(lane.detail
            == "no extractor registered; upgrades owed: 0; ready: 0, deferred: 0, waiting resource: 0, disabled: 0, running: 0, partial: 0, retrying: 0, blocked: 2, rejected: 0, not applicable: 0, empty: 0")
        #expect(DrainStatus.encodeSettled(drains),
                "fact row debt must not extend the corpus-only detached finisher")
    }

    @Test func sweepDrainsDebtWithRegisteredProducerAndLaneRenders() async throws {
        let (kit, handle, estate) = try await openEstate(owner: "sweep-drains")
        defer { Task { try? await kit.close(handle) } }
        try await seedDebt(kit, handle, count: 5)
        #expect(try await estate.countSubjectDebt() == 5)

        try await kit.registerSubjectProducer(StubProducer(), for: handle)
        // Lane renders once the rider is registered, pending = debt.
        let drains = try await kit.drainStatuses(handle, now: Self.captureNow.addingTimeInterval(5))
        let lane = drains.first { $0.name == DrainStatus.subjectBackfillName }
        #expect(lane?.pending == 5, "lane pending must be the presence debt: \(drains)")
        #expect(lane?.detail == "pipeline: stub-v1, refused: 0")

        // Bounded batch: limit 3 writes 3, leaves 2.
        let first = try await kit.subjectBackfillSweep(handle, batchLimit: 3, now: Date())
        #expect(first.written == 3)
        #expect(first.skippedInadmissible == 0)
        #expect(first.remainingDebt == 2)
        // Settled-skip is structural: the second sweep drains the REST.
        let second = try await kit.subjectBackfillSweep(handle, batchLimit: 10, now: Date())
        #expect(second.written == 2)
        #expect(second.remainingDebt == 0)
        // Provenance: every written subject carries the producer's tier.
        let drawers = try await estate.allDrawers()
        let stamped = drawers.filter { $0.subjectPipelineVersion == "stub-v1" }
        #expect(stamped.count == 5)
        // Idempotent rerun: nothing left to enumerate.
        let third = try await kit.subjectBackfillSweep(handle, batchLimit: 10, now: Date())
        #expect(third.written == 0)
    }
}
