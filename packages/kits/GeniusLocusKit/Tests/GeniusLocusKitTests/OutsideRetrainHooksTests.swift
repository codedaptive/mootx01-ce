// OutsideRetrainHooksTests.swift
//
// The hooks a host uses to run a basis retrain outside `reindexCorpus`. Twin
// of `rust/tests/outside_retrain_hooks_tests.rs`.

import CorpusKit
import Testing
@testable import GeniusLocusKit

@Suite("Outside retrain hooks")
struct OutsideRetrainHooksTests {
    /// `retrainingBudget()` answers the backstops (ten million documents,
    /// thirty sweeps, a deadline) until the test seam overrides it, then the
    /// override. `RetrainingBudget.init` raises a zero document limit to 1.
    @Test(arguments: [
        ("no override answers the backstops", nil, 10_000_000, 30, true),
        ("an override answers itself",
         RetrainingBudget(maxDocuments: 0, maxSweeps: Int.max, deadline: nil), 1, Int.max, false),
    ] as [(String, RetrainingBudget?, Int, Int, Bool)])
    func retrainingBudget(
        _ name: String, override: RetrainingBudget?, maxDocuments: Int, maxSweeps: Int, hasDeadline: Bool
    ) async {
        let kit = GeniusLocusKit()
        await kit.setRetrainingBudgetOverride(override)
        let budget = await kit.retrainingBudget()
        #expect(budget.maxDocuments == maxDocuments, "\(name)")
        #expect(budget.maxSweeps == maxSweeps, "\(name)")
        #expect((budget.deadline != nil) == hasDeadline, "\(name)")
    }
}
