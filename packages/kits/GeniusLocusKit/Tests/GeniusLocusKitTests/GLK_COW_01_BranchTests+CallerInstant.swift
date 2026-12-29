// GLK_COW_01_BranchTests+CallerInstant.swift
//
// GLK_COW_01_BranchTests: branch capture and derivation stamping the caller's `now`
// (suite declared in GLK_COW_01_BranchTests.swift).

import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

extension GLK_COW_01_BranchTests {

    // MARK: - Caller write instant

    /// `BranchHandle.capture(_:now:)` stamps the caller's `now` as `filedAt`
    /// on the returned row and on the row the branch recalls.
    @Test
    func branchCaptureStampsCallerInstant() async throws {
        let (kit, handle) = try await openEstate()
        let branch = try await kit.glkDeriveBranch(name: "clock-branch", from: handle, now: Self.writeInstant)
        let frame = CaptureFrame(
            content: "branch-clock-row",
            channel: .typed,
            room: "branch-tests",
            latticeAnchor: .udc("000"),
            addedBy: "branch-tests",
            embeddingModelID: "test-model-v1"
        )
        let stored = try await branch.capture(frame, now: Self.writeInstant)
        #expect(stored.filedAt == Self.writeInstant)
        let recalled = try await recallAll(branch)
        let row = try #require(recalled.first { $0.id == stored.id })
        #expect(row.filedAt == Self.writeInstant)
    }

    /// Both derivation overloads re-capture each snapshot row at the caller's
    /// derivation `now` while keeping the source row's `eventTime`.
    @Test
    func deriveBranchSnapshotStampsCallerInstant() async throws {
        let (kit, handle) = try await openEstate()
        let parentFiledAt = Date(timeIntervalSince1970: 1_700_000_000)
        let eventTime = Date(timeIntervalSince1970: 1_690_000_000)
        let firstDerive = Date(timeIntervalSince1970: 1_750_000_000)
        let secondDerive = Date(timeIntervalSince1970: 1_760_000_000)
        for content in ["snapshot-clock-a", "snapshot-clock-b"] {
            _ = try await kit.capture(handle, CaptureFrame(
                content: content,
                channel: .typed,
                room: "branch-tests",
                latticeAnchor: .udc("000"),
                addedBy: "branch-tests",
                embeddingModelID: "test-model-v1",
                eventTime: eventTime
            ), now: parentFiledAt)
        }

        let child = try await kit.glkDeriveBranch(name: "snapshot-clock", from: handle, now: firstDerive)
        let childRows = try await recallAll(child)
        #expect(childRows.count == 2)
        for row in childRows {
            #expect(row.filedAt == firstDerive, "\(row.content)")
            #expect(row.eventTime == eventTime, "\(row.content)")
        }

        let grandchild = try await kit.glkDeriveBranch(name: "snapshot-clock-2", fromBranch: child, now: secondDerive)
        let grandchildRows = try await recallAll(grandchild)
        #expect(grandchildRows.count == 2)
        for row in grandchildRows {
            #expect(row.filedAt == secondDerive, "\(row.content)")
            #expect(row.eventTime == eventTime, "\(row.content)")
        }
    }

    /// `discard(now:)`, called through `any BranchHandle`, stamps the caller's
    /// `now` on both sentinel estates the released branch holds.
    @Test
    func discardStampsCallerInstant() async throws {
        let (kit, handle) = try await openEstate()
        let branch: any BranchHandle = try await kit.glkDeriveBranch(
            name: "discard-clock", from: handle, now: Self.writeInstant)
        let discardInstant = Date(timeIntervalSince1970: 1_810_000_000)

        try await branch.discard(now: discardInstant)

        let concrete = try #require(branch as? EstateBranch)
        #expect(try await concrete.branchEstate.manifest.createdAt == discardInstant)
        #expect(try await concrete.parentEstate.manifest.createdAt == discardInstant)
    }
}
