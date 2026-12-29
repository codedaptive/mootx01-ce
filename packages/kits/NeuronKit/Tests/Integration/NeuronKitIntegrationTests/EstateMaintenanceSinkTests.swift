import Foundation
import Testing
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import NeuronKit

private let captureNow = Date(timeIntervalSince1970: 1_700_000_000)

/// Tests for EstateMaintenanceSink — the production adapter that binds
/// `MaintenanceProposalSink` to a live GeniusLocusKit estate.
///
/// Coverage plan:
///   § 1  propose round-trip: adapter creates a real Proposal via Estate.propose
///   § 2  recordCycleDiary round-trip: adapter creates a real DiaryEntry
///   § 4  stored diary time equals the cycle instant, at millisecond precision
@Suite("EstateMaintenanceSink — production adapter integration")
struct EstateMaintenanceSinkTests {

    // MARK: - Infrastructure

    private func makeKit() async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "maintenance-sink-test")
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: captureNow)
        let handle = try await kit.open(storage: storage, owner: owner, now: captureNow)
        return (kit, handle)
    }

    private func captureFrame(content: String) -> CaptureFrame {
        CaptureFrame(
            content: content,
            channel: .typed,
            room: "sink-test",
            latticeAnchor: .udc("547"),
            addedBy: "sink-test",
            embeddingModelID: "test-model-v1"
        )
    }

    private let testNow = Date(timeIntervalSince1970: 1_000_000)

    // MARK: - § 1  propose round-trip

    // slow: run alone, it awaits the process's one-time EideticLib FDC load (EstateFDCWarmup, about 55 s on 2026-11-08) before its live estate opens
    // The public adapter proposes through GLK's verb on a captured drawer.
    @Test("propose creates a real Proposal via Estate.propose")
    func proposeCreatesRealProposal() async throws {
        try await withWarmSharedEstateLock {
            let (kit, handle) = try await makeKit()
            let captured = try await kit.capture(handle, captureFrame(content: "maintenance test content"), now: captureNow)
            let frame = ProposeFrame(
                target: captured.id,
                kind: .mutateCandidate,
                justification: "maintenance: decay candidate for testing"
            )
            let sink = EstateMaintenanceSink(handle: handle, kit: kit)
            let proposalNow = Date(timeIntervalSince1970: 1_700_000_123)
            try await sink.propose(frame, now: proposalNow)
            let proposals = try await kit.recallProposals(handle).filter { $0.targetRowID == captured.id }
            #expect(proposals.count == 1)
            let proposal = try #require(proposals.first)
            #expect(proposal.filedAt == proposalNow)
        }
    }

    // MARK: - § 2  recordCycleDiary round-trip

    // slow: run alone, it awaits the process's one-time EideticLib FDC load (EstateFDCWarmup, about 55 s on 2026-11-08) before its live estate opens
    // One maintenance-sink round trip uses a live estate.
    @Test("recordCycleDiary creates a real DiaryEntry via addDiaryEntry")
    func recordCycleDiaryCreatesRealEntry() async throws {
        try await withWarmSharedEstateLock {
            let (kit, handle) = try await makeKit()
            let sink = EstateMaintenanceSink(handle: handle, kit: kit)
            // embeddingModelID is empty — GLK.addDiaryEntry substitutes "no-embedding"
            // for autonomic daemon diary entries that carry no vector.
            let entry = DiaryEntry(
                agentName: "maintenance-daemon",
                entry: "maintenance cycle 1: audit-checked false, "
                    + "decay 0, tombstone 0, byReference-drift 0, "
                    + "proposed 0, suppressed 0",
                topic: "maintenance-cycle",
                wing: "wing_maintenance-daemon",
                room: "diary",
                filedAt: testNow,
                embeddingModelID: ""
            )
            try await sink.recordCycleDiary(entry, now: testNow)
            // Read back via the GLK diary surface.
            let entries = try await kit.readDiaryEntries(
                in: handle,
                agentName: "maintenance-daemon",
                lastN: 10,
                now: testNow
            )
            #expect(entries.count == 1)
            let stored = try #require(entries.first)
            #expect(stored.agentName == "maintenance-daemon")
            #expect(stored.topic == "maintenance-cycle")
            #expect(stored.wing == "wing_maintenance-daemon")
        }
    }

    // MARK: - § 4  Cycle instant reaches the stored diary entry, in ms

    /// The cycle instant 2026-03-14T15:09:26.535Z, with a sub-second part so
    /// that a whole-second comparison cannot hide a unit error.
    private let cycleInstant = Date(timeIntervalSince1970: 1_773_500_966.535)

    /// The same instant as whole epoch milliseconds, written as a literal so
    /// the expectation does not pass through the Double conversion under test.
    private let cycleInstantMillis: Int64 = 1_773_500_966_535

    /// Whole epoch milliseconds of a stored `Date`, rounded to the nearest
    /// millisecond. Rounding rather than truncation, so a Double product that
    /// lands a fraction of a millisecond below the whole value cannot drop one.
    private func epochMillis(_ date: Date) throws -> Int64 {
        try #require(Int64(exactly: (date.timeIntervalSince1970 * 1000).rounded()))
    }

    // Builds the entry as MaintenanceDaemon's cycle does (filedAt: now), records
    // it through the sink, and reads it back through the estate. The stored time
    // must be the cycle instant at millisecond precision.
    // slow: run alone, it awaits the process's one-time EideticLib FDC load (EstateFDCWarmup, about 55 s on 2026-11-08) before its live estate opens
    // Reads the stored millisecond value back from the estate.
    @Test("recordCycleDiary stores the cycle instant as the maintenance diary entry's time, in ms")
    func maintenanceSinkStampsDiaryEntryWithCycleInstant() async throws {
        try await withWarmSharedEstateLock {
            let (kit, handle) = try await makeKit()
            let sink = EstateMaintenanceSink(handle: handle, kit: kit)
            let entry = DiaryEntry(
                agentName: "maintenance-daemon",
                entry: "maintenance cycle 1: audit-checked false, "
                    + "decay 0, tombstone 0, byReference-drift 0, "
                    + "proposed 0, suppressed 0",
                topic: "maintenance-cycle",
                wing: "wing_maintenance-daemon",
                room: "diary",
                filedAt: cycleInstant,
                embeddingModelID: ""
            )
            try await sink.recordCycleDiary(entry, now: cycleInstant)
            let entries = try await kit.readDiaryEntries(
                in: handle,
                agentName: "maintenance-daemon",
                lastN: 10,
                now: cycleInstant
            )
            #expect(entries.count == 1)
            let stored = try #require(entries.first)
            let storedMillis = try epochMillis(stored.filedAt)
            #expect(storedMillis == cycleInstantMillis,
                "diary filedAt must equal the cycle instant in ms (\(cycleInstantMillis)); got \(storedMillis)")
        }
    }
}
