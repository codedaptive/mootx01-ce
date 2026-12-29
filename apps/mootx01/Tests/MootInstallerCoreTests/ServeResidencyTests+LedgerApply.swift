// ServeResidencyTests+LedgerApply.swift
//
// Group (c): the parsed budget lands on a PRIVATE ledger, never
// `ResidentMemoryLedger.shared`.
// Part of the ServeResidencyTests suite (described in ServeResidencyTests.swift).

import Testing
import Foundation
import MootEstateOpen
import PersistenceKit

extension ServeResidencyTests {

    // MARK: - (c) apply to a private ledger

    /// 8 GiB: a fixed physical-memory figure so the resolved ceilings are the
    /// same on every machine (25% = 2 GiB, 50% = 4 GiB).
    private static let eightGiB: UInt64 = 8_589_934_592

    /// A fresh private ledger whose starting cap (1 byte) differs from every
    /// ceiling asserted below, so a test that passes proves `apply` replaced it.
    private func freshLedger() -> ResidentMemoryLedger {
        let ledger = ResidentMemoryLedger(budget: .bytes(1), physicalMemoryBytes: Self.eightGiB)
        #expect(ledger.ceilingBytes == 1, "the starting cap must be the 1-byte sentinel")
        return ledger
    }

    @Test func applyBytesBudgetSetsTheLedgerCeiling() {
        let ledger = freshLedger()
        ServeResidency.parse(rawValue: "ram:512mb").apply(to: ledger, physicalMemoryBytes: Self.eightGiB)
        #expect(ledger.ceilingBytes == 536_870_912)
    }

    @Test func applyUnboundedRemovesTheCap() {
        let ledger = freshLedger()
        ServeResidency.parse(rawValue: "ram:unbounded").apply(to: ledger, physicalMemoryBytes: Self.eightGiB)
        #expect(ledger.ceilingBytes == nil)
    }

    @Test func applyFractionBudgetResolvesAgainstPhysicalMemory() {
        let ledger = freshLedger()
        ServeResidency.parse(rawValue: "ram:50%").apply(to: ledger, physicalMemoryBytes: Self.eightGiB)
        #expect(ledger.ceilingBytes == 4_294_967_296)
    }

    /// A refused value must leave the ledger at the DEFAULT cap, not at the
    /// starting cap: the operator who mistyped a ceiling still gets the 25% bound.
    @Test func applyRefusedValueSetsTheDefaultQuarterOfMemory() {
        let ledger = freshLedger()
        ServeResidency.parse(rawValue: "ram:0mb").apply(to: ledger, physicalMemoryBytes: Self.eightGiB)
        #expect(ledger.ceilingBytes == 2_147_483_648)
    }

    /// The disk-backed hint still configures the ledger with the default 25%
    /// budget: the ledger is process-wide and other stores may still charge it.
    @Test func applyDiskSetsTheDefaultQuarterOfMemory() {
        let ledger = freshLedger()
        ServeResidency.parse(rawValue: "disk").apply(to: ledger, physicalMemoryBytes: Self.eightGiB)
        #expect(ledger.ceilingBytes == 2_147_483_648)
    }
}
