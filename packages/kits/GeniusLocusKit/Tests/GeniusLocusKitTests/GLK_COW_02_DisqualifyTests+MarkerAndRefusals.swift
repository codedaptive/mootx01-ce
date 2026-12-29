// GLK_COW_02_DisqualifyTests+MarkerAndRefusals.swift
// GLK_COW_02_DisqualifyTests: DQ1-DQ5, the marker, promote and merge refusals, discard, and a normal branch (suite declared in GLK_COW_02_DisqualifyTests.swift).

import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

extension GLK_COW_02_DisqualifyTests {

    // MARK: - DQ1: disqualify sets the marker and keeps the reason

    /// `disqualify(reason:)` sets `isDisqualified` and stores the reason
    /// verbatim. The status stays `.active`: disqualification is a marker, not
    /// a lifecycle transition.
    @Test
    func disqualifySetsMarkerAndKeepsReason() async throws {
        let (kit, handle) = try await openEstate()
        let branch = try await kit.glkDeriveBranch(name: "dq1-branch", from: handle, now: Self.writeInstant)
        #expect(branch.disqualificationReason == nil, "a fresh branch carries no marker")

        try await branch.disqualify(reason: lossReason)

        #expect(branch.isDisqualified)
        #expect(branch.disqualificationReason == lossReason)
        #expect(branch.status == .active, "disqualify must not change the lifecycle status")
    }

    // MARK: - DQ2: promote refuses a disqualified branch

    /// Promoting a disqualified branch throws `branchDisqualified` carrying the
    /// branch id and the stored reason. The parent gains nothing and the
    /// branch keeps its marker.
    @Test
    func promoteRefusesDisqualifiedBranch() async throws {
        let (kit, handle) = try await openEstate()
        let branch = try await kit.glkDeriveBranch(name: "dq2-branch", from: handle, now: Self.writeInstant)
        _ = try await captureInBranch(branch, content: "dq2-branch-row")
        try await branch.disqualify(reason: lossReason)

        do {
            try await kit.glkPromoteBranch(branch, replacing: handle, now: Self.writeInstant)
            Issue.record("expected glkPromoteBranch to refuse a disqualified branch")
        } catch let error as GeniusLocusKitError {
            guard case let .branchDisqualified(branchID, reason) = error else {
                Issue.record("expected GeniusLocusKitError.branchDisqualified, got \(error)")
                return
            }
            #expect(branchID == branch.branchID)
            #expect(reason == lossReason)
        }

        let parentRows = try await recallAll(kit: kit, handle: handle)
        #expect(!parentRows.contains(where: { $0.content == "dq2-branch-row" }),
            "a refused promotion must not land the branch row in the parent")
        #expect(branch.status == .active)
        #expect(branch.disqualificationReason == lossReason)
    }

    // MARK: - DQ3: merge refuses a disqualified branch

    /// Merging a row out of a disqualified branch throws `branchDisqualified`
    /// with the same payload as promotion, and the parent is unchanged.
    @Test
    func mergeRefusesDisqualifiedBranch() async throws {
        let (kit, handle) = try await openEstate()
        let branch = try await kit.glkDeriveBranch(name: "dq3-branch", from: handle, now: Self.writeInstant)
        let row = try await captureInBranch(branch, content: "dq3-branch-row")
        try await branch.disqualify(reason: lossReason)

        let parentBefore = try await recallAll(kit: kit, handle: handle)
        do {
            _ = try await kit.glkMergeDrawers([row.id], from: branch, into: handle, now: Self.writeInstant)
            Issue.record("expected glkMergeDrawers to refuse a disqualified branch")
        } catch let error as GeniusLocusKitError {
            guard case let .branchDisqualified(branchID, reason) = error else {
                Issue.record("expected GeniusLocusKitError.branchDisqualified, got \(error)")
                return
            }
            #expect(branchID == branch.branchID)
            #expect(reason == lossReason)
        }

        let parentAfter = try await recallAll(kit: kit, handle: handle)
        #expect(parentAfter.count == parentBefore.count,
            "a refused merge must leave the parent unchanged")
        #expect(!parentAfter.contains(where: { $0.content == "dq3-branch-row" }),
            "a refused merge must not land the branch row in the parent")
        #expect(branch.status == .active)
        #expect(branch.disqualificationReason == lossReason)
    }

    // MARK: - DQ4: discard accepts a disqualified branch and clears the marker

    /// Discarding a disqualified branch succeeds. The status becomes
    /// `.discarded` and the marker is cleared. A later promotion is refused as
    /// `branchNotActive` (the terminal status), not as `branchDisqualified`.
    @Test
    func discardAcceptsDisqualifiedAndClearsMarker() async throws {
        let (kit, handle) = try await openEstate()
        let branch = try await kit.glkDeriveBranch(name: "dq4-branch", from: handle, now: Self.writeInstant)
        try await branch.disqualify(reason: lossReason)

        try await branch.discard(now: Self.writeInstant)

        #expect(branch.status == .discarded)
        #expect(!branch.isDisqualified)
        #expect(branch.disqualificationReason == nil, "discard must clear the marker")

        do {
            try await kit.glkPromoteBranch(branch, replacing: handle, now: Self.writeInstant)
            Issue.record("expected glkPromoteBranch to refuse a discarded branch")
        } catch let error as GeniusLocusKitError {
            guard case let .branchNotActive(branchID, status) = error else {
                Issue.record("expected GeniusLocusKitError.branchNotActive, got \(error)")
                return
            }
            #expect(branchID == branch.branchID)
            #expect(status == .discarded)
        }
    }

    // MARK: - DQ5: a normal branch is unaffected

    /// A branch that was never disqualified reports no marker and promotes
    /// normally to `.won`. This guards the new guard against false positives.
    @Test
    func normalBranchUnaffected() async throws {
        let (kit, handle) = try await openEstate()
        let branch = try await kit.glkDeriveBranch(name: "dq5-branch", from: handle, now: Self.writeInstant)
        _ = try await captureInBranch(branch, content: "dq5-branch-row")

        #expect(!branch.isDisqualified)
        #expect(branch.disqualificationReason == nil)

        try await kit.glkPromoteBranch(branch, replacing: handle, now: Self.writeInstant)

        #expect(branch.status == .won)
        let parentRows = try await recallAll(kit: kit, handle: handle)
        #expect(parentRows.contains(where: { $0.content == "dq5-branch-row" }),
            "an undisqualified branch must promote its row into the parent")
    }
}
