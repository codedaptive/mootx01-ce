import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

/// Copy-on-write branch substrate tests — GLK-COW-01.
///
/// Invariant GLK SPEC I-7: branch derivation never modifies the parent estate.
/// Every test that writes to a branch verifies the parent is untouched.
@Suite("Copy-on-write branches")
struct GLK_COW_01_BranchTests {

    static let writeInstant = Date(timeIntervalSince1970: 1_800_000_000)

    // MARK: - Helpers

    /// Open a fresh estate through GeniusLocusKit backed by in-memory storage.
    func openEstate(owner: String = "test-owner") async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let credentials = OwnerCredentials(ownerIdentifier: owner)
        _ = try await LocusKit.Estate.create(storage: storage, owner: credentials, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: credentials, now: fixedReferenceTime)
        return (kit, handle)
    }

    /// Capture one drawer into an estate through the GLK verb surface.
    func captureOne(kit: GeniusLocusKit, handle: EstateHandle, content: String) async throws -> Drawer {
        let frame = CaptureFrame(
            content: content,
            channel: .typed,
            room: "branch-tests",
            latticeAnchor: .udc("000"),
            addedBy: "branch-tests",
            embeddingModelID: "test-model-v1"
        )
        return try await kit.capture(handle, frame, now: Self.writeInstant)
    }

    /// Recall all active drawers from an estate through the GLK verb surface.
    ///
    /// Uses `.full` hydration so callers can check `content` values directly.
    /// Per spec § 7.3, `.structured` returns `content = ""` (no blob reads),
    /// which would break tests 7 and 8 that match by content after promotion/merge.
    func recallAll(kit: GeniusLocusKit, handle: EstateHandle) async throws -> [Drawer] {
        let frame = RecallFrame(
            filterChain: [.unconfirmed],
            hydrationLevel: .full,
            ordering: .byEventTimeDesc
        )
        return try await kit.recall(handle, frame, now: Self.writeInstant.addingTimeInterval(2))
    }

    // MARK: - Test 1: deriveBranch returns active BranchHandle

    /// `glkDeriveBranch` returns a handle with `status == .active`.
    @Test
    func deriveBranchReturnsActiveHandle() async throws {
        let (kit, handle) = try await openEstate()
        let branch = try await kit.glkDeriveBranch(name: "test-branch", from: handle, now: Self.writeInstant)
        #expect(branch.status == .active)
        #expect(!branch.name.isEmpty)
    }

    // MARK: - Test 2: capture writes to branch, not parent

    /// `BranchHandle.capture` writes to the branch estate only.
    /// Rows captured into the branch must not appear in the parent (GLK SPEC I-7).
    @Test
    func branchCaptureDoesNotModifyParent() async throws {
        let (kit, handle) = try await openEstate()
        // Capture one row into the parent so we have a known parent state.
        _ = try await captureOne(kit: kit, handle: handle, content: "parent-row")
        let parentRowsBefore = try await recallAll(kit: kit, handle: handle)

        let branch = try await kit.glkDeriveBranch(name: "isolation-branch", from: handle, now: Self.writeInstant)
        let branchFrame = CaptureFrame(
            content: "branch-only-row",
            channel: .typed,
            room: "branch-tests",
            latticeAnchor: .udc("000"),
            addedBy: "branch-tests",
            embeddingModelID: "test-model-v1"
        )
        _ = try await branch.capture(branchFrame, now: Self.writeInstant.addingTimeInterval(1))

        let parentRowsAfter = try await recallAll(kit: kit, handle: handle)
        // Parent row count must not increase after a branch capture.
        #expect(parentRowsBefore.count == parentRowsAfter.count,
            "I-7 violated: parent estate modified by branch capture")
    }

    // MARK: - Test 3: recall from branch includes branch-only rows

    /// `BranchHandle.recall` returns rows captured into the branch.
    @Test
    func branchRecallIncludesBranchRows() async throws {
        let (kit, handle) = try await openEstate()
        let branch = try await kit.glkDeriveBranch(name: "recall-branch", from: handle, now: Self.writeInstant)

        let branchFrame = CaptureFrame(
            content: "branch-exclusive-content",
            channel: .typed,
            room: "branch-tests",
            latticeAnchor: .udc("000"),
            addedBy: "branch-tests",
            embeddingModelID: "test-model-v1"
        )
        let stored = try await branch.capture(branchFrame, now: Self.writeInstant.addingTimeInterval(1))

        let recallFrame = RecallFrame(
            filterChain: [.unconfirmed],
            hydrationLevel: .structured,
            ordering: .byEventTimeDesc
        )
        let branchRows = try await branch.recall(recallFrame, now: Self.writeInstant.addingTimeInterval(1))
        #expect(branchRows.contains(where: { $0.id == stored.id }),
            "Branch recall should return the branch-captured row")
    }

    // MARK: - Test 4: parent recall does NOT see branch-only rows (GLK SPEC I-7)

    /// Rows captured into a branch must be invisible to the parent estate's recall.
    @Test
    func parentRecallDoesNotSeeBranchRows() async throws {
        let (kit, handle) = try await openEstate()
        let branch = try await kit.glkDeriveBranch(name: "invisible-branch", from: handle, now: Self.writeInstant)

        let branchFrame = CaptureFrame(
            content: "branch-only-content",
            channel: .typed,
            room: "branch-tests",
            latticeAnchor: .udc("000"),
            addedBy: "branch-tests",
            embeddingModelID: "test-model-v1"
        )
        let stored = try await branch.capture(branchFrame, now: Self.writeInstant.addingTimeInterval(1))

        let parentRows = try await recallAll(kit: kit, handle: handle)
        #expect(!parentRows.contains(where: { $0.id == stored.id }),
            "I-7 violated: parent estate can see branch-only row")
    }

    // MARK: - Test 5: discard transitions status to .discarded

    /// `BranchHandle.discard(now:)` transitions the branch status to `.discarded`.
    @Test
    func discardTransitionsStatus() async throws {
        let (kit, handle) = try await openEstate()
        let branch = try await kit.glkDeriveBranch(name: "discard-branch", from: handle, now: Self.writeInstant)
        #expect(branch.status == .active)

        try await branch.discard(now: Self.writeInstant)
        #expect(branch.status == .discarded)
    }

    // MARK: - Test 6: discard releases rows, retains the status shell

    /// A discarded branch releases its heavy row copy (DoS fix — a
    /// derive→discard loop must not accumulate row copies), but the O(1)
    /// status shell is retained so a later promote or merge is refused as
    /// `branchNotActive` (CognitionKit C-5).
    @Test
    func discardReleasesRowsKeepingStatusShell() async throws {
        let (kit, handle) = try await openEstate()
        let branch = try await kit.glkDeriveBranch(name: "audit-branch", from: handle, now: Self.writeInstant)

        let branchFrame = CaptureFrame(
            content: "released-on-discard",
            channel: .typed,
            room: "branch-tests",
            latticeAnchor: .udc("000"),
            addedBy: "branch-tests",
            embeddingModelID: "test-model-v1"
        )
        _ = try await branch.capture(branchFrame, now: Self.writeInstant.addingTimeInterval(1))

        try await branch.discard(now: Self.writeInstant)
        #expect(branch.status == .discarded)

        let recallFrame = RecallFrame(
            filterChain: [.unconfirmed],
            hydrationLevel: .structured,
            ordering: .byEventTimeDesc
        )
        let branchRows = try await branch.recall(recallFrame, now: Self.writeInstant.addingTimeInterval(1))
        #expect(branchRows.isEmpty,
            "Discarded branch releases its rows; only the status shell is retained")
    }

    /// Recall `branch` rows matching the unconfirmed filter at `.full` hydration,
    /// at `writeInstant`.
    func recallAll(_ branch: any BranchHandle) async throws -> [Drawer] {
        try await branch.recall(RecallFrame(
            filterChain: [.unconfirmed],
            hydrationLevel: .full,
            ordering: .byEventTimeDesc
        ), now: Self.writeInstant)
    }

    // The active-branch quota semantics (refuse past maxActiveBranches;
    // terminal branches free a slot) are covered by the fast in-memory Rust
    // test `active_branch_quota_bounds_live_branches_and_terminal_frees_a_slot`
    // in branches/quota_and_stamp_tests.rs — the logic is a byte-mirror. Reproducing it in Swift
    // would require 64 real estate-backed derivations (heavy per-derive
    // setup), exceeding the unit-test time budget, so the Swift leg is proven
    // through the parity contract rather than a duplicated slow test.
}
