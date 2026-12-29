// LedgerBranch.swift
//
// The branch half of the in-memory ledger twin MigrationBenchmarkTests runs
// the recipe on; BranchLedger.swift holds the kit half.

import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import Synchronization
@testable import CognitionKit
import CognitionKitTestSupport

/// An in-memory twin of GLK's `EstateBranch` for the tests that run the recipe
/// without an estate. Each behaviour mirrors GLK's: `capture` mints a drawer
/// filed at `now`; `recall` keeps the rows that pass the frame's
/// `.contentMatches` filters and LocusKit's default sensitivity ceiling
/// (`BitmapEvaluator.insertDefaults`, at most `.elevated`), so a `.restricted`
/// capture is withheld; `disqualify` applies `EstateBranch.disqualify`'s guards
/// in its order; `discard(now:)` sets `.discarded`, clears the marker, drops the
/// rows and records the caller's instant in `discardedAt`. `FakeBranchHandle`
/// does not serve here: promote and merge move a branch to `.won` or `.merged`
/// mid-test, and its status changes only on discard.
final class LedgerBranch: BranchHandle {
    private struct State {
        var status: BranchStatus = .active
        var disqualificationReason: String?
        var discardedAt: Date?
        var rows: [(drawer: Drawer, sensitivity: AdjectiveSensitivity)] = []
    }

    let branchID = BranchID()
    let name: String
    let lineageDepth = 1
    private let state = Mutex(State())

    init(name: String) {
        self.name = name
    }

    var status: BranchStatus { state.withLock { $0.status } }
    var disqualificationReason: String? { state.withLock { $0.disqualificationReason } }
    var isDisqualified: Bool { disqualificationReason != nil }
    var discardedAt: Date? { state.withLock { $0.discardedAt } }

    /// The ledger's terminal transitions (promote, merge) set the status here.
    func setStatus(_ status: BranchStatus) {
        state.withLock { $0.status = status }
    }

    func capture(_ frame: CaptureFrame, now: Date) async throws -> Drawer {
        let drawer = makeTestDrawer(content: frame.content, filedAt: now, eventTime: now)
        state.withLock { $0.rows.append((drawer: drawer, sensitivity: frame.sensitivity)) }
        return drawer
    }

    func recall(_ frame: RecallFrame, now: Date) async throws -> [Drawer] {
        let needles = frame.filterChain.compactMap { filter -> String? in
            guard case .contentMatches(let text) = filter else { return nil }
            return text
        }
        return state.withLock { state in
            state.rows
                .filter { $0.sensitivity.rawValue <= AdjectiveSensitivity.elevated.rawValue }
                .filter { row in needles.allSatisfy { row.drawer.content.contains($0) } }
                .map { $0.drawer }
        }
    }

    func discard(now: Date) async throws {
        state.withLock {
            $0.status = .discarded
            $0.disqualificationReason = nil
            $0.rows = []
            $0.discardedAt = now
        }
    }

    func disqualify(reason: String) async throws {
        let refusal: GeniusLocusKitError? = state.withLock { state in
            guard state.status == .active else {
                return .branchNotActive(branchID: branchID, status: state.status)
            }
            guard !reason.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty else {
                return .emptyDisqualificationReason(branchID: branchID)
            }
            if let existing = state.disqualificationReason {
                return .branchDisqualified(branchID: branchID, reason: existing)
            }
            state.disqualificationReason = reason
            return nil
        }
        if let refusal { throw refusal }
    }

    func compareToParent(over interval: DateInterval, now: Date) async throws -> DifferentialReport {
        throw FakeUnscripted(verb: "compareToParent")
    }
}
