// ServeResidencyTests+Parse.swift
//
// Groups (a) and (b): accepted values parse to their (hint, budget); refused
// values fall back to ram-resident / 25% of RAM and warn verbatim.
// Part of the ServeResidencyTests suite (described in ServeResidencyTests.swift).

import Testing
import Foundation
import MootEstateOpen
import PersistenceKit

extension ServeResidencyTests {

    // MARK: - (a) accepted values

    /// Every accepted value parses to its (hint, budget) and carries no warning.
    @Test("accepted value parses to its hint and budget, no warning",
          arguments: ServeResidencyTests.acceptedVectors)
    func acceptedValueParses(vector: AcceptedVector) {
        let parsed = ServeResidency.parse(rawValue: vector.raw)
        #expect(parsed.hint == vector.hint)
        #expect(parsed.budget == vector.budget)
        #expect(parsed.warning == nil,
                "an accepted value must not produce a refusal line: \(parsed.warning ?? "")")
    }

    /// The largest accepted mebibyte count must be exactly `Int.max - 2^20 + 1`
    /// bytes. Stated arithmetically so a typo in the acceptedVectors literal (ServeResidencyTests.swift) cannot hide a
    /// wrong boundary: the literal is checked against the derivation.
    @Test func largestAcceptedMebibyteCountIsTheLargestProductThatFitsInInt() {
        let parsed = ServeResidency.parse(rawValue: "ram:8796093022207mb")
        #expect(parsed.budget == .bytes(Int.max - (1 << 20) + 1))
        #expect(parsed.warning == nil)
    }

    // MARK: - (b) refused values

    /// Every refused value falls back to ram-resident with the default 25%
    /// budget and carries the refusal line, verbatim, naming the raw value.
    @Test("refused value falls back to ram / 25% and warns verbatim",
          arguments: ServeResidencyTests.refusedVectors)
    func refusedValueFallsBackAndWarns(vector: RefusedVector) {
        let parsed = ServeResidency.parse(rawValue: vector.raw)
        #expect(parsed.hint == .ramResident)
        #expect(parsed.budget == .systemFraction(0.25))
        #expect(parsed.warning != nil, "a refused value must produce a refusal line")
        let warning = parsed.warning ?? ""
        #expect(warning.contains(vector.refusal.fragment),
                "refusal line must contain '\(vector.refusal.fragment)': \(warning)")
        #expect(warning.contains("MOOTX01_RESIDENCY='\(vector.raw)'"),
                "refusal line must name the raw value as typed: \(warning)")
        #expect(warning == vector.refusal.line(for: vector.raw),
                "refusal line must equal the established operator-facing text")
    }

    /// ServeResidency is Equatable (the serve command and its tests compare whole
    /// parses): equal inputs, case-insensitively, give equal values; a different
    /// hint or a warning makes them unequal.
    @Test func equalityFollowsHintBudgetAndWarning() {
        #expect(ServeResidency.parse(rawValue: "ram") == ServeResidency.parse(rawValue: ""))
        #expect(ServeResidency.parse(rawValue: "RAM:50%") == ServeResidency.parse(rawValue: "ram:50%"))
        #expect(ServeResidency.parse(rawValue: "disk") != ServeResidency.parse(rawValue: "ram"))
        // A refusal has the same (hint, budget) as plain "ram" but carries a
        // warning, so the two must not compare equal.
        #expect(ServeResidency.parse(rawValue: "fast") != ServeResidency.parse(rawValue: "ram"))
    }
}
