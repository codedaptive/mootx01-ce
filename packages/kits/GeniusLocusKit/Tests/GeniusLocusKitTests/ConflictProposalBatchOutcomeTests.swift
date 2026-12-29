// Tests ConflictProposalBatchOutcome.swift.
import Testing
import LocusKit
@testable import GeniusLocusKit

@Suite
struct ConflictProposalBatchOutcomeTests {
    @Test
    func staleEqualityComparesEveryField() {
        let outcome = ConflictProposalBatchOutcome.stale(index: 1, sourceDrawerID: "a", targetDrawerID: "b")
        #expect(outcome == .stale(index: 1, sourceDrawerID: "a", targetDrawerID: "b"))
        #expect(outcome != .stale(index: 2, sourceDrawerID: "a", targetDrawerID: "b"))
        #expect(outcome != .stale(index: 1, sourceDrawerID: "x", targetDrawerID: "b"))
        #expect(outcome != .stale(index: 1, sourceDrawerID: "a", targetDrawerID: "y"))
    }

    @Test
    func filedEqualityComparesResults() {
        let outcome = ConflictProposalBatchOutcome.filed([.settled])
        #expect(outcome == .filed([.settled]))
        #expect(outcome != .filed([]))
        #expect(outcome != .filed([.settled, .settled]))
    }

    @Test
    func filedNeverEqualsStale() {
        let outcome = ConflictProposalBatchOutcome.filed([])
        #expect(outcome != .stale(index: 0, sourceDrawerID: "a", targetDrawerID: "b"))
    }
}
