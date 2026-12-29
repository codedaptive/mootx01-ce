// Branch lifecycle, copy timestamps, dreaming drains and corpus frame coverage.
// See GENIUSLOCUSKIT_SPEC § B-11 and branch lifecycle,
// GENIUSLOCUSKIT_INTERFACE migration API, and Brain/GeniusLocusKit+drainDreamingItems.swift.
// Rust twins are in rust/tests/glk_branch_drain_uncovered.rs except where noted.

import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

@Suite("Branch refusals, copy stamps, dreaming drain and corpus frames")
struct GLKNeuronUncoveredTests {
    private static let writeInstant = Date(timeIntervalSince1970: 1_700_000_000)
    private static let operationInstant = Date(timeIntervalSince1970: 1_700_086_400)

    private func openEstate(owner: String = "glk-uncovered-owner") async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let credentials = OwnerCredentials(ownerIdentifier: owner)
        _ = try await LocusKit.Estate.create(storage: storage, owner: credentials, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: credentials, now: fixedReferenceTime)
        return (kit, handle)
    }

    private func frame(_ content: String) -> CaptureFrame {
        CaptureFrame(content: content, channel: .typed, room: "uncovered-tests",
                     latticeAnchor: .udc("000"), addedBy: "uncovered-tests",
                     embeddingModelID: "test-model-v1", eventTime: Self.writeInstant)
    }

    private func recallAll(_ kit: GeniusLocusKit, _ handle: EstateHandle) async throws -> [Drawer] {
        try await kit.recall(handle, RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .full,
                                                 ordering: .byEventTimeDesc), now: Self.operationInstant)
    }

    /// SPEC B-11 (`branchNotActive`); Rust twin: promote_branch_refuses_terminal_branch.
    @Test
    func promoteBranchRefusesTerminalBranch() async throws {
        let (kit, handle) = try await openEstate()
        let branch = try await kit.glkDeriveBranch(name: "terminal-promote", from: handle, now: Self.writeInstant)
        _ = try await branch.capture(frame("promoted-row"), now: Self.writeInstant)
        try await kit.glkPromoteBranch(branch, replacing: handle, now: Self.writeInstant)
        #expect(branch.status == .won)
        await #expect(throws: GeniusLocusKitError.branchNotActive(branchID: branch.branchID, status: .won)) {
            try await kit.glkPromoteBranch(branch, replacing: handle, now: Self.writeInstant)
        }
        #expect(try await recallAll(kit, handle).map(\.content) == ["promoted-row"])
    }

    /// SPEC B-11 (`branchNotActive`); Rust twin: merge_drawers_refuses_terminal_branch.
    @Test
    func mergeDrawersRefusesTerminalBranch() async throws {
        let (kit, handle) = try await openEstate()
        let branch = try await kit.glkDeriveBranch(name: "terminal-merge", from: handle, now: Self.writeInstant)
        let row = try await branch.capture(frame("merged-after-won"), now: Self.writeInstant)
        try await kit.glkPromoteBranch(branch, replacing: handle, now: Self.writeInstant)
        #expect(branch.status == .won)
        await #expect(throws: GeniusLocusKitError.branchNotActive(branchID: branch.branchID, status: .won)) {
            try await kit.glkMergeDrawers([row.id], from: branch, into: handle, now: Self.writeInstant)
        }
        #expect(try await recallAll(kit, handle).map(\.content) == ["merged-after-won"])
    }

    /// SPEC B-11 (`branchNotTracked`); no Rust twin here: br6_discard_and_not_tracked_guard
    /// in rust/src/branches/lifecycle_tests.rs covers promotion of an untracked branch.
    @Test
    func promoteBranchRefusesUntrackedBranch() async throws {
        let (kit, handle) = try await openEstate()
        let (foreignKit, foreignHandle) = try await openEstate(owner: "foreign-owner")
        let foreign = try await foreignKit.glkDeriveBranch(name: "foreign-promote", from: foreignHandle, now: Self.writeInstant)
        _ = try await foreign.capture(frame("foreign-promote-row"), now: Self.writeInstant)
        // This exercises registry membership, not the `as? EstateBranch` cast guard in `glkPromoteBranch` (Verbs/GeniusLocusKit+glkPromoteBranch.swift).
        await #expect(throws: GeniusLocusKitError.branchNotTracked(branchID: foreign.branchID)) {
            try await kit.glkPromoteBranch(foreign, replacing: handle, now: Self.writeInstant)
        }
        #expect(try await recallAll(kit, handle).isEmpty)
    }

    /// SPEC B-11 (`branchNotTracked`); Rust twin: merge_drawers_refuses_untracked_branch.
    @Test
    func mergeDrawersRefusesUntrackedBranch() async throws {
        let (kit, handle) = try await openEstate()
        let (foreignKit, foreignHandle) = try await openEstate(owner: "foreign-owner")
        let foreign = try await foreignKit.glkDeriveBranch(name: "foreign-merge", from: foreignHandle, now: Self.writeInstant)
        let row = try await foreign.capture(frame("foreign-merge-row"), now: Self.writeInstant)
        await #expect(throws: GeniusLocusKitError.branchNotTracked(branchID: foreign.branchID)) {
            try await kit.glkMergeDrawers([row.id], from: foreign, into: handle, now: Self.writeInstant)
        }
        #expect(try await recallAll(kit, handle).isEmpty)
    }

    /// SPEC B-11; Rust twin: promote_branch_stamps_promoted_rows_with_given_now.
    @Test
    func promoteBranchStampsPromotedRowsWithGivenNow() async throws {
        let (kit, handle) = try await openEstate()
        let branch = try await kit.glkDeriveBranch(name: "promote-clock", from: handle, now: Self.writeInstant)
        _ = try await branch.capture(frame("promote-clock-row"), now: Self.writeInstant)
        try await kit.glkPromoteBranch(branch, replacing: handle, now: Self.operationInstant)
        let rows = try await recallAll(kit, handle)
        #expect(rows.count == 1)
        let row = try #require(rows.first)
        #expect(row.content == "promote-clock-row")
        #expect(row.filedAt == Date(timeIntervalSince1970: 1_700_086_400))
        #expect(row.eventTime == Date(timeIntervalSince1970: 1_700_000_000))
    }

    /// SPEC B-11; Rust twin: merge_drawers_stamps_merged_rows_with_given_now.
    @Test
    func mergeDrawersStampsMergedRowsWithGivenNow() async throws {
        let (kit, handle) = try await openEstate()
        let branch = try await kit.glkDeriveBranch(name: "merge-clock", from: handle, now: Self.writeInstant)
        let selected = try await branch.capture(frame("merge-clock-row"), now: Self.writeInstant)
        let report = try await kit.glkMergeDrawers([selected.id], from: branch, into: handle, now: Self.operationInstant)
        #expect(report.merged == [selected.id])
        let rows = try await recallAll(kit, handle)
        #expect(rows.count == 1)
        let row = try #require(rows.first)
        #expect(row.content == "merge-clock-row")
        #expect(row.filedAt == Date(timeIntervalSince1970: 1_700_086_400))
        #expect(row.eventTime == Date(timeIntervalSince1970: 1_700_000_000))
    }

    /// `drainDreamingItems` in Brain/GeniusLocusKit+drainDreamingItems.swift; Rust twin: drain_dreaming_items_drains_once. Reclaim leaves Done jobs consumed but resets claims without Done so they drain again.
    @Test
    func drainDreamingItemsDrainsOnce() async throws {
        let (kit, handle) = try await openEstate()
        var captured: [Drawer] = []
        for content in ["dream-row-one", "dream-row-two", "dream-row-three"] {
            captured.append(try await kit.capture(handle, frame(content), now: Self.writeInstant))
        }
        let request = GLKRecallRequest(
            frame: RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .structured,
                               limit: 50, ordering: .byEventTimeDesc),
            mode: .locusOnly, scoring: .raw, limit: 50, fallback: .failClosed, origin: .external)
        let result = try await kit.recall(handle, request, now: Self.operationInstant)
        #expect(Set(result.drawers.map(\.id)) == Set(captured.map(\.id)))
        let first = try await kit.drainDreamingItems(for: handle)
        #expect(first.count == 1)
        let window = try #require(first.first)
        #expect(window.count == 3)
        #expect(Set(window) == Set(captured.map(\.id)))
        await kit.reclaimStaleDreamingJobs(for: handle)
        #expect(await kit.dreamingQueuePendingCount(for: handle) == 0)
        #expect(try await kit.drainDreamingItems(for: handle) == [])
    }

    /// INTERFACE `ExternalCorpus`, SPEC `asRecallFrames()`.
    /// Swift-only: Rust's ExternalCorpus has no as_recall_frames (rust/src/migration/mod.rs).
    @Test
    func asRecallFramesYieldsOneFramePerEntryInOrder() throws {
        let alpha = ExternalEntry(id: "a", content: "alpha", tags: [])
        let bravo = ExternalEntry(id: "b", content: "bravo", tags: [])
        let charlie = ExternalEntry(id: "c", content: "charlie", tags: [])
        #expect(ExternalCorpus(name: "empty", entries: []).asRecallFrames().count == 0)
        #expect(ExternalCorpus(name: "single", entries: [alpha]).asRecallFrames().count == 1)
        let frames = ExternalCorpus(name: "three", entries: [alpha, bravo, charlie]).asRecallFrames()
        try #require(frames.count == 3)
        for (index, expected) in ["alpha", "bravo", "charlie"].enumerated() {
            #expect(frames[index].filterChain.contains { filter in
                if case .contentMatches(let content) = filter { return content == expected }
                return false
            })
        }
    }
}
