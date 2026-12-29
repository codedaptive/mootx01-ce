// BranchLedger.swift
//
// The kit half of the in-memory ledger twin MigrationBenchmarkTests runs the
// recipe on; LedgerBranch.swift holds the branch half.

import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import Synchronization
@testable import CognitionKit
import CognitionKitTestSupport

/// The kit side of the twin: the branch registry the read seam's
/// `branchHandle(for:)` resolves through, and the recipe's derive and promote
/// hooks. Derive mints and registers an active branch, as `glkDeriveBranch`
/// does. Promote follows `glkPromoteBranch`'s guard order: an untracked branch
/// is `branchNotTracked`, a non-active one `branchNotActive`, a marked one
/// `branchDisqualified`; otherwise the branch becomes `.won`. The registry is
/// locked because the recipe derives its plans' branches concurrently.
final class BranchLedger: Sendable {
    let reads = RecipeEstateReadsFake()
    private let branches = Mutex<[BranchID: LedgerBranch]>([:])

    /// A ledger whose fake resolves branch ids through its registry.
    static func make() async -> BranchLedger {
        let ledger = BranchLedger()
        await ledger.reads.scriptBranchHandle { [weak ledger] id in ledger?.branch(id) }
        return ledger
    }

    /// The tracked branch with this id, nil when the ledger derived none.
    func branch(_ id: BranchID) -> LedgerBranch? {
        branches.withLock { $0[id] }
    }

    /// Mint and register an active branch.
    func derive(_ name: String) -> LedgerBranch {
        let branch = LedgerBranch(name: name)
        branches.withLock { $0[branch.branchID] = branch }
        return branch
    }

    /// Promote a tracked active, unmarked branch to `.won`.
    func promote(_ handle: any BranchHandle) throws {
        guard let branch = branch(handle.branchID) else {
            throw GeniusLocusKitError.branchNotTracked(branchID: handle.branchID)
        }
        guard branch.status == .active else {
            throw GeniusLocusKitError.branchNotActive(branchID: branch.branchID, status: branch.status)
        }
        if let reason = branch.disqualificationReason {
            throw GeniusLocusKitError.branchDisqualified(branchID: branch.branchID, reason: reason)
        }
        branch.setStatus(.won)
    }

    /// A merge out of a tracked branch leaves it `.merged`, as `glkMergeDrawers` does.
    func merge(_ handle: any BranchHandle) {
        branch(handle.branchID)?.setStatus(.merged)
    }

    /// A recipe whose derive and promote hooks go to this ledger.
    var recipe: MigrationBenchmark {
        var recipe = MigrationBenchmark()
        recipe.deriveBranchHook = { [self] name, _, _, _ in derive(name) }
        recipe.promoteBranchHook = { [self] branch, _, _, _ in try promote(branch) }
        return recipe
    }
}
