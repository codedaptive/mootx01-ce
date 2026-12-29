// ResidentIndexBudgetTests.swift
//
// Covers ResidentIndexBudget.resolveCeiling, which resolves the cap of the
// process-wide ResidentMemoryLedger (PERSISTENCEKIT_SPEC I-22a).
//
// The ceiling-resolution formula is asserted against fixed literal inputs, so a change
// to the formula fails this test.
//
// No storage is opened here — all tests are pure struct/enum method calls.

import Testing
import Foundation
import PersistenceKit

@Suite("ResidentIndexBudget")
struct ResidentIndexBudgetTests {

    // MARK: - resolveCeiling — cross-port agreement literals

    /// Cross-port literal: 0.25 × 8 GiB = 2,147,483,648 bytes exactly.
    ///
    /// Passing physicalMemoryBytes explicitly keeps the result machine-independent:
    /// tests run identically on a 16 GiB dev laptop and a 128 GiB build host.
    @Test("systemFraction 0.25 resolves to 2 GiB against 8 GiB physical memory")
    func systemFractionResolves8GiBLiteral() {
        // 8 GiB in bytes: 8 × 1024^3 = 8_589_934_592.
        // 8_589_934_592 × 0.25 = 2_147_483_648.
        // Must produce 2_147_483_648 for these inputs.
        let ceiling = ResidentIndexBudget.systemFraction(0.25)
            .resolveCeiling(physicalMemoryBytes: 8_589_934_592)
        #expect(ceiling == 2_147_483_648)
    }

    // MARK: - unbounded case

    /// .unbounded always returns nil: the ledger applies no cap.
    @Test("unbounded resolveCeiling returns nil regardless of physical memory")
    func unboundedReturnsNil() {
        let withMemory = ResidentIndexBudget.unbounded
            .resolveCeiling(physicalMemoryBytes: 8_589_934_592)
        let noMemory = ResidentIndexBudget.unbounded
            .resolveCeiling(physicalMemoryBytes: 0)
        #expect(withMemory == nil)
        #expect(noMemory == nil)
    }

    // MARK: - explicit bytes case

    /// .bytes(N) returns N regardless of host memory.
    ///
    /// The explicit ceiling is honoured even when physicalMemoryBytes == 0 (undetectable
    /// RAM). Discarding an explicitly-configured ceiling because detection failed would
    /// give the operator no cap at all — the opposite of their intent.
    @Test("explicit bytes ceiling is honoured regardless of physical memory")
    func explicitBytesHonoured() {
        let ceiling8GiB = ResidentIndexBudget.bytes(1_024)
            .resolveCeiling(physicalMemoryBytes: 8_589_934_592)
        let ceilingZero = ResidentIndexBudget.bytes(1_024)
            .resolveCeiling(physicalMemoryBytes: 0)
        #expect(ceiling8GiB == 1_024)
        #expect(ceilingZero == 1_024)
    }

    // MARK: - undetectable memory

    /// When physicalMemoryBytes == 0 the host RAM is undetectable. .systemFraction
    /// returns nil rather than guessing a ceiling — a wrong guess would refuse every
    /// charge on an unknown platform, silently sending every float-lane query to the table scan.
    @Test("systemFraction returns nil when physical memory is undetectable (bytes = 0)")
    func systemFractionUndetectableMemory() {
        let ceiling = ResidentIndexBudget.systemFraction(0.25)
            .resolveCeiling(physicalMemoryBytes: 0)
        #expect(ceiling == nil)
    }
}
