// GLK_COW_01_BranchTests+PromoteMerge.swift
//
// GLK_COW_01_BranchTests: tests 7 to 10, promote, merge, lineage depth and
// compareToParent (suite declared in GLK_COW_01_BranchTests.swift).

import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

extension GLK_COW_01_BranchTests {

    // MARK: - Test 7: glkPromoteBranch — parent rows match branch rows

    /// After promotion the parent estate contains what the branch contained.
    @Test
    func promoteBranchReplacesParentRows() async throws {
        let (kit, handle) = try await openEstate()

        // Capture one row into the parent before branching.
        _ = try await captureOne(kit: kit, handle: handle, content: "original-parent-row")

        let branch = try await kit.glkDeriveBranch(name: "promote-branch", from: handle, now: Self.writeInstant)

        // Add a branch-only row — this should end up in the parent after promotion.
        let branchFrame = CaptureFrame(
            content: "branch-row-that-promotes",
            channel: .typed,
            room: "branch-tests",
            latticeAnchor: .udc("000"),
            addedBy: "branch-tests",
            embeddingModelID: "test-model-v1"
        )
        let branchRow = try await branch.capture(branchFrame, now: Self.writeInstant.addingTimeInterval(1))

        try await kit.glkPromoteBranch(branch, replacing: handle, now: Self.writeInstant)

        // The promoted row must now be readable from the parent estate.
        let parentRows = try await recallAll(kit: kit, handle: handle)
        // Promotion re-captures content into the parent (new IDs are minted);
        // match by content rather than ID since CaptureFrame has no id field.
        #expect(parentRows.contains(where: { $0.content == "branch-row-that-promotes" }),
            "After promotion the branch row must appear in the parent estate")
        // Branch status must be .won after promotion.
        #expect(branch.status == .won)
        _ = branchRow
    }

    // MARK: - Test 8: glkMergeDrawers — selected drawers appear in parent

    /// Cherry-picked drawers appear in the parent; non-selected branch rows do not.
    @Test
    func mergeDrawersSelectivelyPropagatesToParent() async throws {
        let (kit, handle) = try await openEstate()
        let branch = try await kit.glkDeriveBranch(name: "merge-branch", from: handle, now: Self.writeInstant)

        // Capture two rows into the branch — only one will be cherry-picked.
        let framePick = CaptureFrame(
            content: "picked-row",
            channel: .typed,
            room: "branch-tests",
            latticeAnchor: .udc("000"),
            addedBy: "branch-tests",
            embeddingModelID: "test-model-v1"
        )
        let frameSkip = CaptureFrame(
            content: "skipped-row",
            channel: .typed,
            room: "branch-tests",
            latticeAnchor: .udc("000"),
            addedBy: "branch-tests",
            embeddingModelID: "test-model-v1"
        )
        let pickedRow = try await branch.capture(framePick, now: Self.writeInstant.addingTimeInterval(1))
        let skippedRow = try await branch.capture(frameSkip, now: Self.writeInstant.addingTimeInterval(2))

        let report = try await kit.glkMergeDrawers([pickedRow.id], from: branch, into: handle, now: Self.writeInstant)

        let parentRows = try await recallAll(kit: kit, handle: handle)

        // Merge re-captures content into the parent (new IDs are minted);
        // match by content rather than ID since CaptureFrame has no id field.
        #expect(parentRows.contains(where: { $0.content == "picked-row" }),
            "Merged drawer must appear in parent estate")
        // The skipped row must NOT appear in the parent.
        #expect(!parentRows.contains(where: { $0.content == "skipped-row" }),
            "Non-selected branch row must not propagate to parent")
        // MergeReport must list the picked row's branch ID.
        #expect(report.merged.contains(pickedRow.id))
        _ = skippedRow
    }

    // MARK: - Test 9: lineageDepth is 1 for first-gen, 2 for branch-of-branch

    /// `lineageDepth` reports generation count: 1 for a direct branch, 2 for
    /// a branch derived from another branch.
    ///
    /// Uses the branch-overload of `glkDeriveBranch` which takes `from branch:`
    /// instead of `from handle:` to derive from an existing branch.
    @Test
    func lineageDepth() async throws {
        let (kit, handle) = try await openEstate()
        let branch1 = try await kit.glkDeriveBranch(name: "gen1", from: handle, now: Self.writeInstant)
        #expect(branch1.lineageDepth == 1)

        // Derive a second-generation branch from the first branch.
        let branch2 = try await kit.glkDeriveBranch(name: "gen2", fromBranch: branch1, now: Self.writeInstant.addingTimeInterval(1))
        #expect(branch2.lineageDepth == 2)
    }

    // MARK: - Test 10: compareToParent returns non-empty report when branch has new rows

    /// `compareToParent` must return a non-empty `DifferentialReport` when the
    /// branch contains rows added after derivation.
    @Test
    func compareToParentDetectsNewRows() async throws {
        let (kit, handle) = try await openEstate()
        let branch = try await kit.glkDeriveBranch(name: "diff-branch", from: handle, now: Self.writeInstant)

        // Add a row to the branch after derivation.
        let branchFrame = CaptureFrame(
            content: "new-in-branch",
            channel: .typed,
            room: "branch-tests",
            latticeAnchor: .udc("000"),
            addedBy: "branch-tests",
            embeddingModelID: "test-model-v1"
        )
        _ = try await branch.capture(branchFrame, now: Self.writeInstant.addingTimeInterval(1))

        let interval = DateInterval(start: Date.distantPast, end: Date.distantFuture)
        let report = try await branch.compareToParent(over: interval, now: Self.writeInstant.addingTimeInterval(1))

        #expect(!report.newInBranch.isEmpty,
            "compareToParent must detect rows added to branch after derivation")
    }
}
