// MigrationBenchmarkTests.swift
//
// Tests of the MigrationBenchmark recipe. Most run the recipe without an
// estate: its derive and promote hooks and the read seam's `branchHandle(for:)`
// go to an in-memory branch ledger that mirrors GLK's branch verbs (see
// `BranchLedger`). The end-to-end tests marked `// slow:` keep a real
// GeniusLocusKit estate, over in-memory or durable SQLite storage, for GLK's own
// COW branches, captures, benchmark rows, promote guard.
// Coverage includes:
// branch derivation + id-correlated population, the C-13 zero-silent-
// loss gate (pass AND fail), survivor ranking, gated promotion, the
// disqualified-branch marker (`run` marks a disqualified plan's branch and
// never discards it), the discard-only confirm step (`confirmDiscard`,
// I-4), the disqualified-promotion guard (C-5), the empty-plans guard, and the
// caller's confirmation instant on the encode jobs a promotion enqueues
// (`MigrationConfirmationInstantTests`, in the CognitionKitIntegrationTests target).
//
// ISOLATION: tests that call MigrationBenchmark.run() hold the shared
// mode of cognitionTestMutex (cognitionTestMutexInstance.swift). Recipe-run
// metrics go through the process-wide Intellectus singleton. Emitters may run
// together, but not beside a telemetry test that holds the exclusive mode
// while changing the singleton or counting emissions.
//
// Tests that throw BEFORE the telemetry emit site (empty plans, duplicate
// names) or that do not call run() do not need the lock.
//
// This file holds the suite and its shared helpers. Its fixed instants are in
// benchmarkNow.swift and confirmationNow.swift (Tests/CognitionKitTests) and
// branchSetupNow.swift (Tests/CognitionKitTestSupport). The tests live in the
// MigrationBenchmarkTests+<Part>.swift extensions, one per section, except
// `MigrationConfirmationInstantTests`; the ledger twin is in LedgerBranch.swift
// and BranchLedger.swift.

import Testing
import Foundation
import CorpusKit
import GeniusLocusKit
import LocusKit
import NeuronKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import QueueKit
import Synchronization
@testable import CognitionKit
import CognitionKitTestSupport

@Suite("MigrationBenchmarkTests")
struct MigrationBenchmarkTests {

    func makeEstate() async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(
                estateID: UUID(), backend: .inMemory))
        let handle = try await kit.open(
            storage: storage,
            owner: OwnerCredentials(ownerIdentifier: "migration-test"), now: benchmarkNow)
        return (kit, handle)
    }

    /// A ledger for the hooks and the read seam, an unopened kit (only the hooks
    /// receive it, and they ignore it) and a test handle.
    func makeSeam() async -> (BranchLedger, GeniusLocusKit, EstateHandle) {
        (await BranchLedger.make(), GeniusLocusKit(), makeTestHandle())
    }

    func plan(_ name: String, room: String, code: String) -> MigrationPlan {
        MigrationPlan(
            name: name, room: room, latticeCode: code,
            embeddingModelID: "test-v1", sensitivity: .normal)
    }

    /// Two plans over one clean two-entry corpus. `sealed` is captured at
    /// `.restricted`, a tier LocusKit's default recall ceiling withholds, so its
    /// benchmark finds none of its captures and the C-13 gate disqualifies it.
    /// `open` is `.normal` and survives. The origin is shared by every plan, so
    /// sensitivity is the per-plan lever that splits one run into a survivor and
    /// a disqualified plan.
    func mixedInput() -> MigrationBenchmark.Input {
        let origin = ExternalCorpus(name: "src", entries: [
            ExternalEntry(id: "a", content: "alpha topic concerning felines", tags: []),
            ExternalEntry(id: "b", content: "beta topic concerning canines", tags: []),
        ])
        return MigrationBenchmark.Input(
            origin: origin,
            plans: [
                plan("open", room: "r1", code: "000"),
                MigrationPlan(
                    name: "sealed", room: "r2", latticeCode: "100",
                    embeddingModelID: "test-v1", sensitivity: .restricted),
            ], now: benchmarkNow)
    }

    /// Three clean plans over one two-entry corpus. Every plan is `.normal`, so
    /// each survives the C-13 gate and every branch starts Active and unmarked.
    /// The by-id confirm needs at least one Active winner, and these tests use
    /// several branches in terminal statuses, so one run supplies all of them.
    func cleanTrioInput() -> MigrationBenchmark.Input {
        let origin = ExternalCorpus(name: "src", entries: [
            ExternalEntry(id: "a", content: "alpha topic concerning felines", tags: []),
            ExternalEntry(id: "b", content: "beta topic concerning canines", tags: []),
        ])
        return MigrationBenchmark.Input(
            origin: origin,
            plans: [
                plan("alpha", room: "r1", code: "000"),
                plan("bravo", room: "r2", code: "100"),
                plan("charlie", room: "r3", code: "200"),
            ], now: benchmarkNow)
    }

    /// Derive a branch on the ledger, capture one row into it, and merge that
    /// row out. The merge leaves the branch in `.merged`, one of the two terminal
    /// statuses the refusals name, as GLK's merge does.
    func makeMergedBranch(ledger: BranchLedger) async throws -> any BranchHandle {
        let branch = ledger.derive("merged")
        try await mergeOneRow(from: branch, ledger: ledger)
        return branch
    }

    /// Capture one row into a ledger branch and merge it out, which leaves the
    /// branch `.merged`. `makeMergedBranch` does the same on a fresh branch
    /// outside any run output. Applied to a branch a run derived, the branch
    /// stays in the run's `branchesByPlan`, so the by-name refusal sees it as a
    /// loser.
    func mergeOneRow(from branch: any BranchHandle, ledger: BranchLedger) async throws {
        _ = try await branch.capture(LocusKit.CaptureFrame(
            content: "merged row",
            channel: .typed,
            room: "r-merged",
            latticeAnchor: LocusKit.LatticeAnchor.udc("000"),
            addedBy: "migration-test",
            embeddingModelID: "test-v1"), now: branchSetupNow)
        ledger.merge(branch)
    }
}
