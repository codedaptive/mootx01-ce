// FakeBranchHandle.swift
//
// An in-memory `BranchHandle` for the migration hooks and the
// `branchHandle(for:)` fake.

import Foundation
@testable import GeniusLocusKit
import LocusKit
@testable import NeuronKit
import Synchronization
@testable import CognitionKit
import CognitionKitTestSupport

final class FakeBranchHandle: BranchHandle {
    private struct State {
        var status: BranchStatus
        var disqualificationReason: String?
        var captured: [Drawer] = []
        var discardCount = 0
        var discardedAt: Date?
    }

    let branchID: BranchID
    let name: String
    let lineageDepth = 1
    private let state: Mutex<State>

    init(branchID: BranchID = UUID(), name: String = "branch", status: BranchStatus = .active,
         disqualificationReason: String? = nil) {
        self.branchID = branchID
        self.name = name
        self.state = Mutex(State(status: status, disqualificationReason: disqualificationReason))
    }

    var status: BranchStatus { state.withLock { $0.status } }
    var disqualificationReason: String? { state.withLock { $0.disqualificationReason } }
    var isDisqualified: Bool { disqualificationReason != nil }
    var captured: [Drawer] { state.withLock { $0.captured } }
    var discardCount: Int { state.withLock { $0.discardCount } }
    var discardedAt: Date? { state.withLock { $0.discardedAt } }

    func capture(_ frame: CaptureFrame, now: Date) async throws -> Drawer {
        let drawer = makeTestDrawer(content: frame.content, filedAt: now)
        state.withLock { $0.captured.append(drawer) }
        return drawer
    }

    func recall(_ frame: RecallFrame, now: Date) async throws -> [Drawer] {
        captured
    }

    func discard(now: Date) async throws {
        state.withLock {
            $0.status = .discarded
            $0.disqualificationReason = nil
            $0.discardCount += 1
            $0.discardedAt = now
        }
    }

    func disqualify(reason: String) async throws {
        state.withLock { $0.disqualificationReason = reason }
    }

    func compareToParent(over interval: DateInterval, now: Date) async throws -> DifferentialReport {
        throw FakeUnscripted(verb: "compareToParent")
    }
}
