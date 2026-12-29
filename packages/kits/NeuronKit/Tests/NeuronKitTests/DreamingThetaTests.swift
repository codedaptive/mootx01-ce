// DreamingThetaTests.swift
//
// Conformance tests for the shared REM-cycle dispatch table.
//
// Covers:
//   Table structure — remCycleTable has four entries in the correct order.

import Testing
import Foundation
import GeniusLocusKit
@testable import NeuronKit

// MARK: - Table structure

@Suite("REM dispatch table (T11)")
struct RemCycleTableTests {

    @Test("remCycleTable has four entries")
    func tableHasFourEntries() {
        #expect(remCycleTable.count == 4)
    }

    @Test("remCycleTable first entry is ALPHA")
    func firstEntryIsAlpha() {
        #expect(remCycleTable[0].kind == .alpha)
        #expect(remCycleTable[0].name == "REM-ALPHA")
        #expect(remCycleTable[0].cadenceSecs == 300)
    }

    @Test("remCycleTable second entry is THETA")
    func secondEntryIsTheta() {
        #expect(remCycleTable[1].kind == .theta)
        #expect(remCycleTable[1].name == "REM-THETA")
        #expect(remCycleTable[1].cadenceSecs == 86_400)
    }

    @Test("remCycleTable third entry is BETA")
    func thirdEntryIsBeta() {
        #expect(remCycleTable[2].kind == .beta)
        #expect(remCycleTable[2].name == "REM-BETA")
    }

    @Test("remCycleTable fourth entry is OMEGA")
    func fourthEntryIsOmega() {
        #expect(remCycleTable[3].kind == .omega)
        #expect(remCycleTable[3].name == "REM-OMEGA")
    }

    @Test("RemCycleKind.allCases covers all four kinds")
    func allCasesCoversAll() {
        let kinds = Set(RemCycleKind.allCases)
        #expect(kinds.contains(.alpha))
        #expect(kinds.contains(.theta))
        #expect(kinds.contains(.beta))
        #expect(kinds.contains(.omega))
    }

    /// Rust twin: `default_policy_alpha_tick_is_300_s`.
    @Test("default dreaming policy ticks REM-ALPHA every 300 s")
    func defaultPolicyAlphaTickIs300Seconds() {
        #expect(DreamingPolicy.default.tickIntervalMs == 300_000)
        #expect(DreamingPolicy().tickIntervalMs == 300_000)
    }
}
