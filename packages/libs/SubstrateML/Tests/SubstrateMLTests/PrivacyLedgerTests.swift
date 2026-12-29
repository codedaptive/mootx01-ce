// PrivacyLedgerTests.swift
//
// Unit tests of `PrivacyLedger` (PrivacyLedger.swift).

import Foundation
import Testing
import SubstrateTypes
@testable import SubstrateML

extension TierAscendingQueryTests {
    // MARK: - Privacy ledger

    @Test("a fresh ledger reports the full daily budget as remaining")
    func ledgerStartsFull() {
        let peer = UUID()
        let ledger = PrivacyLedger(dailyBudget: DPParameters(epsilon: 1.0, delta: 1e-6))
        let rem = ledger.remaining(peer: peer)
        #expect(rem.epsilon == 1.0)
        #expect(rem.delta == 1e-6)
        #expect(ledger.canConsume(peer: peer, query: DPParameters(epsilon: 0.5, delta: 0)))
    }

    @Test("consume debits the budget and eventually refuses over-budget queries")
    func ledgerConsumeAndRefuse() {
        let peer = UUID()
        var ledger = PrivacyLedger(dailyBudget: DPParameters(epsilon: 1.0, delta: 1e-6))
        ledger.consume(peer: peer, query: DPParameters(epsilon: 0.8, delta: 0))
        #expect(abs(ledger.remaining(peer: peer).epsilon - 0.2) < 1e-9)
        // 0.8 already spent; a 0.5 query would exceed the 1.0 budget.
        #expect(ledger.canConsume(peer: peer, query: DPParameters(epsilon: 0.5, delta: 0)) == false)
    }

    @Test("dailyReset restores the full budget")
    func ledgerDailyReset() {
        let peer = UUID()
        var ledger = PrivacyLedger(dailyBudget: DPParameters(epsilon: 1.0, delta: 1e-6))
        ledger.consume(peer: peer, query: DPParameters(epsilon: 0.9, delta: 0))
        ledger.dailyReset()
        #expect(ledger.remaining(peer: peer).epsilon == 1.0)
    }
}
