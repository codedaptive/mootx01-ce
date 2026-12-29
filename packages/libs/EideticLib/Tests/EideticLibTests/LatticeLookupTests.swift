// LatticeLookupTests.swift
// Anchor shape and classification of well-formed codes absent from the canon.

import Testing
import Foundation
@testable import EideticLib
import LatticeLib

@Suite("FDC lookup contract")
struct FDCLookupTests {

    // A well-formed code absent from the canon is pending — the
    //    valid-but-unknown contract — and round-trips intact.
    @Test("well-formed code absent from canon is pending and round-trips")
    func wellFormedCodeAbsentFromCanonIsPendingAndRoundTrips() throws {
        // "999.99" is well-formed grammar but not in the known-code set.
        let knownCodes: Set<String> = ["100"]
        let state = EideticLib.classifyLatticeCode("999.99", knownCodes: knownCodes)
        #expect(state == .pending("999.99"))
        #expect(state.isWellFormed)

        let data = try JSONEncoder().encode(state)
        let decoded = try JSONDecoder().decode(LatticeCodeState.self, from: data)
        #expect(decoded == state, "pending code must round-trip intact")
        #expect(decoded.rawCode == "999.99")
    }

    // Anchor shape: the FDC code is the stored property `code`.
    @Test("anchor exposes the FDC code as code")
    func anchorExposesFdcCodeAsCode() {
        // Shape is a property of the type, so a constructed anchor proves it without loading FDC.
        let anchor = Anchor(code: "540", wikidataQID: "Q2329", confidence: 32, dataVersion: "1.0.0")
        let mirror = Mirror(reflecting: anchor)
        let labels = mirror.children.compactMap { $0.label }
        #expect(labels.contains("code"), "Anchor must expose code")
        #expect(!labels.contains("udcCode"), "Anchor must not expose udcCode")
    }
}
