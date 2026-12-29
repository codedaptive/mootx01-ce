// GLK_COW_01_BranchTests+FieldPreservation.swift
//
// GLK_COW_01_BranchTests: tests 11 to 14 and the vault-class case, derive, promote and
// merge keeping wing, vault bit and exportability (suite declared in GLK_COW_01_BranchTests.swift).

import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

extension GLK_COW_01_BranchTests {

    // MARK: - Test 11: derive preserves wing (wing-integrity, Finding A)

    /// A drawer captured into the parent in a non-default wing must land in the
    /// SAME wing in the branch estate after derivation.
    ///
    /// Before this fix `EstateBranch.init` built CaptureFrame without the `wing`
    /// field, silently re-filing every derived row into the default "Agentic Memory"
    /// wing regardless of its original wing. Grant/federation boundary violations
    /// like this are silent data-routing bugs — content becomes visible to filters
    /// scoped to the wrong wing.
    @Test
    func deriveBranchPreservesWing() async throws {
        let (kit, handle) = try await openEstate()
        // Capture a row into the parent in a non-default wing ("User Canon").
        let frame = CaptureFrame(
            content: "wing-tagged-content",
            channel: .typed,
            room: "wing-room",
            latticeAnchor: .udc("000"),
            addedBy: "wing-integrity-test",
            embeddingModelID: "test-model-v1",
            wing: "User Canon"
        )
        _ = try await kit.capture(handle, frame, now: Self.writeInstant)

        // Derive a branch — the snapshot copy must preserve the wing.
        let branch = try await kit.glkDeriveBranch(name: "wing-check-branch", from: handle, now: Self.writeInstant)

        // Recall from the branch with full hydration and verify the wing is preserved.
        let recallFrame = RecallFrame(
            filterChain: [.unconfirmed],
            hydrationLevel: .full,
            ordering: .byEventTimeDesc
        )
        let branchRows = try await branch.recall(recallFrame, now: Self.writeInstant)
        let branchRow = try #require(branchRows.first(where: { $0.content == "wing-tagged-content" }),
            "Branch should contain the parent's wing-tagged row after derivation")

        // The wing is encoded in the node tree: the branch row's parentNodeId points to
        // a room node whose parent is the wing node. Verify via recall filter — recall
        // with a wing filter should surface the row.
        let wingFilterFrame = RecallFrame(
            filterChain: [.unconfirmed, .inWing("User Canon")],
            hydrationLevel: .structured,
            ordering: .byEventTimeDesc
        )
        let wingRows = try await branch.recall(wingFilterFrame, now: Self.writeInstant)
        #expect(wingRows.contains(where: { $0.id == branchRow.id }),
            "Derived branch row must be in 'User Canon' wing — wing was dropped before this fix")
    }

    // MARK: - Test 12: promote preserves wing (wing-integrity, Finding A)

    /// A drawer captured into the parent in a non-default wing must land in the
    /// SAME wing after derive → capture-in-branch → promote.
    ///
    /// Specifically: rows that were already in the parent's branch snapshot are
    /// NOT promoted (only branch-new rows are). This test captures a wing-tagged
    /// row DIRECTLY INTO THE BRANCH (post-derivation) so it qualifies as a new
    /// row that glkPromoteBranch will re-capture into the parent.
    @Test
    func promoteBranchPreservesWing() async throws {
        let (kit, handle) = try await openEstate()

        // Derive an empty branch.
        let branch = try await kit.glkDeriveBranch(name: "promote-wing-branch", from: handle, now: Self.writeInstant)

        // Capture a wing-tagged row directly into the branch (post-derivation → new row).
        let frame = CaptureFrame(
            content: "branch-wing-tagged",
            channel: .typed,
            room: "wing-room",
            latticeAnchor: .udc("000"),
            addedBy: "wing-integrity-test",
            embeddingModelID: "test-model-v1",
            wing: "User Canon"
        )
        _ = try await branch.capture(frame, now: Self.writeInstant.addingTimeInterval(1))

        // Promote — the new branch row should land in "User Canon" in the parent.
        try await kit.glkPromoteBranch(branch, replacing: handle, now: Self.writeInstant)

        // Recall from the parent with a wing filter.
        let wingFilterFrame = RecallFrame(
            filterChain: [.unconfirmed, .inWing("User Canon")],
            hydrationLevel: .full,
            ordering: .byEventTimeDesc
        )
        let parentWingRows = try await kit.recall(handle, wingFilterFrame, now: Self.writeInstant.addingTimeInterval(1))
        #expect(parentWingRows.contains(where: { $0.content == "branch-wing-tagged" }),
            "Promoted branch row must land in 'User Canon' wing — wing was dropped before this fix")
    }

    // MARK: - Test 13: merge preserves wing (wing-integrity, Finding A)

    /// A drawer cherry-picked via glkMergeDrawers must land in its original wing
    /// in the parent estate, not the default wing.
    @Test
    func mergeDrawersPreservesWing() async throws {
        let (kit, handle) = try await openEstate()
        let branch = try await kit.glkDeriveBranch(name: "merge-wing-branch", from: handle, now: Self.writeInstant)

        // Capture a wing-tagged row into the branch.
        let frame = CaptureFrame(
            content: "merge-wing-tagged",
            channel: .typed,
            room: "wing-room",
            latticeAnchor: .udc("000"),
            addedBy: "wing-integrity-test",
            embeddingModelID: "test-model-v1",
            wing: "User Canon"
        )
        let captured = try await branch.capture(frame, now: Self.writeInstant.addingTimeInterval(1))

        // Cherry-pick the row into the parent.
        _ = try await kit.glkMergeDrawers([captured.id], from: branch, into: handle, now: Self.writeInstant)

        // Recall from the parent with a wing filter.
        let wingFilterFrame = RecallFrame(
            filterChain: [.unconfirmed, .inWing("User Canon")],
            hydrationLevel: .full,
            ordering: .byEventTimeDesc
        )
        let parentWingRows = try await kit.recall(handle, wingFilterFrame, now: Self.writeInstant.addingTimeInterval(1))
        #expect(parentWingRows.contains(where: { $0.content == "merge-wing-tagged" }),
            "Merged branch row must land in 'User Canon' wing — wing was dropped before this fix")
    }

    // MARK: - Vault-class bit 30 survives every copy (ruling V1 A)

    /// Derive, merge and promote keep the vault-class bit 30 (and the feature
    /// flags) through `Drawer.captureFeatureFlags`. Rust twin:
    /// `derive_merge_and_promote_keep_the_vault_class_bit`.
    @Test
    func copiesKeepVaultClass() async throws {
        let (kit, handle) = try await openEstate()
        func vault(_ content: String) -> CaptureFrame {
            CaptureFrame(content: content, channel: .importedFile, room: "vault-room", latticeAnchor: .udc("000"),
                         addedBy: "vault-author", embeddingModelID: "test-model-v1",
                         featureFlags: [.isVaultClass, .hasLinks])
        }
        _ = try await kit.capture(handle, vault("parent vault note"), now: Self.writeInstant)

        // Derive: the branch copy keeps bit 30 and the feature flags.
        let branch = try await kit.glkDeriveBranch(name: "vault-derive", from: handle, now: Self.writeInstant)
        let all = RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .full, ordering: .byEventTimeDesc)
        let copy = try #require(try await branch.recall(all, now: Self.writeInstant).first { $0.content == "parent vault note" })
        #expect(copy.isVaultClass && copy.hasFeatureFlag(.hasLinks))

        // Merge: a vault drawer captured in the branch lands in the parent marked.
        let picked = try await branch.capture(vault("merged vault note"), now: Self.writeInstant.addingTimeInterval(1))
        _ = try await kit.glkMergeDrawers([picked.id], from: branch, into: handle, now: Self.writeInstant)
        // Promote: a second branch's vault drawer lands in the parent marked.
        let promoted = try await kit.glkDeriveBranch(name: "vault-promote", from: handle, now: Self.writeInstant)
        _ = try await promoted.capture(vault("promoted vault note"), now: Self.writeInstant.addingTimeInterval(2))
        try await kit.glkPromoteBranch(promoted, replacing: handle, now: Self.writeInstant)

        let parent = try await kit.recall(handle, all, now: Self.writeInstant.addingTimeInterval(2))
        for content in ["merged vault note", "promoted vault note"] {
            let row = try #require(parent.first { $0.content == content })
            #expect(row.isVaultClass, "\(content) keeps bit 30")
            #expect(!row.hasFeatureFlag(.isLockedZone), "\(content): bit 18 is never set")
        }
    }

    // MARK: - Test 14: derive preserves exportability (Finding A — field audit)

    /// A born-public drawer must remain public after derivation.
    /// Exportability is a security field — silently re-privatizing it would
    /// break recall filters scoped to exportable content.
    @Test
    func deriveBranchPreservesExportability() async throws {
        let (kit, handle) = try await openEstate()
        let frame = CaptureFrame(
            content: "born-public-content",
            channel: .typed,
            room: "pub-room",
            latticeAnchor: .udc("000"),
            addedBy: "wing-integrity-test",
            embeddingModelID: "test-model-v1",
            exportability: .public_
        )
        _ = try await kit.capture(handle, frame, now: Self.writeInstant)

        let branch = try await kit.glkDeriveBranch(name: "exportability-branch", from: handle, now: Self.writeInstant)

        let recallFrame = RecallFrame(
            filterChain: [.unconfirmed],
            hydrationLevel: .full,
            ordering: .byEventTimeDesc
        )
        let rows = try await branch.recall(recallFrame, now: Self.writeInstant)
        let row = try #require(rows.first(where: { $0.content == "born-public-content" }))
        #expect(row.exportability == .public_,
            "Exportability must be preserved on derive — born-public row went private before fix")
    }
}
