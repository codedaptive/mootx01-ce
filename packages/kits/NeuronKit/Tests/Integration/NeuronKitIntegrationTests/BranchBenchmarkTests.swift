import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import GeniusLocusKit
@testable import NeuronKit

private let captureNow = Date(timeIntervalSince1970: 1_700_000_000)

/// Branch-ops tests.
///
/// Covers (peer-file mirror): BranchOps.swift through an in-memory estate.
///
/// Covers `deriveBranchStampsSnapshotRowsWithGivenNow`. The scripted benchmark
/// cases are in Tests/NeuronKitTests/BranchBenchmarkTests.swift.
/// GLK_COW_01_BranchTests.swift and GLK's rust/src/branches.rs tests cover
/// derivation, lineage depth, promote-to-won and merging requested drawers.
/// GLK_COW_02_DisqualifyTests.swift tests discarded-promotion refusal; Rust's
/// br6_discard_and_not_tracked_guard tests untracked-promotion refusal.
/// GeniusLocusKit's GLKNeuronUncoveredTests.swift tests the won and untracked
/// promote and merge refusals; its rust/tests/glk_branch_drain_uncovered.rs tests
/// the Rust won-promotion, won-merge and untracked-merge refusals (Rust untracked
/// promotion: br6 above).
///
/// Branch-operation setup mirrors `GLK_COW_01_BranchTests`: an in-memory
/// estate opened through `GeniusLocusKit` and captured into through the
/// branch handle.
@Suite("Branch ops + migration benchmark")
struct BranchBenchmarkTests {

    // MARK: - Helpers

    /// Open a fresh estate through GeniusLocusKit backed by in-memory
    /// storage. Mirrors the canonical GLK-COW-01 estate-open helper.
    private func openEstate(owner: String = "nk-br-01-owner") async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let credentials = OwnerCredentials(ownerIdentifier: owner)
        _ = try await LocusKit.Estate.create(storage: storage, owner: credentials, now: captureNow)
        let handle = try await kit.open(storage: storage, owner: credentials, now: captureNow)
        return (kit, handle)
    }

    /// Derivation stamps snapshot rows with the given time and preserves their event time.
    /// Rust twin: derive_branch_stamps_snapshot_rows_with_given_now
    // slow: run alone, it awaits the process's one-time EideticLib FDC load (EstateFDCWarmup, about 55 s on 2026-11-08) before its live estate opens
    // Exercises a public branch operation against a live estate.
    @Test("deriveBranch files snapshot rows at the given now and keeps their eventTime")
    func deriveBranchStampsSnapshotRowsWithGivenNow() async throws {
        try await withWarmSharedEstateLock {
            let (kit, handle) = try await openEstate()
            let frame = CaptureFrame(
                content: "snapshot-row",
                channel: .typed,
                room: "study",
                latticeAnchor: .udc("0"),
                addedBy: "alice",
                embeddingModelID: "test-v1"
            )
            _ = try await kit.capture(handle, frame, now: captureNow)
            let derivedNow = captureNow.addingTimeInterval(86_400)

            let branch = try await NeuronKit.deriveBranch(name: "snapshot-time", from: handle, in: kit, now: derivedNow)
            let rows = try await branch.recall(RecallFrame(
                filterChain: [.unconfirmed],
                hydrationLevel: .structured,
                ordering: .byEventTimeDesc
            ), now: derivedNow)
            #expect(rows.count == 1)
            let row = try #require(rows.first)
            #expect(row.filedAt == derivedNow)
            #expect(row.eventTime == captureNow)
        }
    }
}
