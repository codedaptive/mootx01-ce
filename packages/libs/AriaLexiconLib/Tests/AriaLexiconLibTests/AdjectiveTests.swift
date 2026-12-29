// AdjectiveTests.swift
//
// Pins the four adjective categories and the trust category's seven named
// values, including their LocusKit raw tiers. Other categories' values stay
// in LocusKit.

import Foundation
import Testing
@testable import AriaLexiconLib

@Suite("Adjective")
struct AdjectiveTests {

    @Test("The adjective category count is fixed at four (I-8)")
    func adjectiveCountIsFour() {
        #expect(Adjective.allCases.count == 4)
    }

    @Test("The four categories are state, trust, sensitivity, exportability")
    func categoryIdentities() {
        #expect(Adjective.allCases == [.state, .trust, .sensitivity, .exportability])
    }

    @Test("Adjective encodes to its camelCase wire string in JSON and decodes back")
    func adjectiveWireStringsRoundTrip() throws {
        let cases: [(Adjective, String)] = [
            (.state, "state"),
            (.trust, "trust"),
            (.sensitivity, "sensitivity"),
            (.exportability, "exportability"),
        ]
        #expect(cases.map(\.0) == Adjective.allCases)
        for (adjective, wireString) in cases {
            let data = try JSONEncoder().encode(adjective)
            #expect(String(decoding: data, as: UTF8.self) == "\"\(wireString)\"")
            #expect(try JSONDecoder().decode(Adjective.self, from: data) == adjective)
        }
    }

    @Test("Adjective raw values are stable and round-trip")
    func rawValueIdentity() {
        #expect(Adjective.state.rawValue == "state")
        #expect(Adjective.trust.rawValue == "trust")
        #expect(Adjective.sensitivity.rawValue == "sensitivity")
        #expect(Adjective.exportability.rawValue == "exportability")
        for adjective in Adjective.allCases {
            #expect(Adjective(rawValue: adjective.rawValue) == adjective)
        }
    }
}

@Suite("TrustValue")
struct TrustValueTests {
    @Test("Trust has seven named values")
    func trustValueCountIsSeven() {
        #expect(TrustValue.allCases.count == 7)
    }

    @Test("Trust values retain their declaration order")
    func trustValueDeclarationOrder() {
        #expect(TrustValue.allCases == [
            .verbatim, .observed, .imported, .canonical, .derived, .proposed, .ambient,
        ])
    }

    @Test("Trust bitmap raws match LocusKit")
    func trustValueBitmapRawsMatchLocusKit() {
        let cases: [(TrustValue, Int)] = [
            (.verbatim, 0),
            (.observed, 1),
            (.imported, 2),
            (.canonical, 3),
            (.derived, 4),
            (.proposed, 5),
            (.ambient, 6),
        ]
        #expect(cases.map(\.0) == TrustValue.allCases)
        for (value, bitmapRaw) in cases {
            #expect(value.bitmapRaw == bitmapRaw)
        }
        #expect(TrustValue.ambient.bitmapRaw == 6)
    }

    @Test("Trust values encode and decode their wire strings")
    func trustValueWireStringsRoundTrip() throws {
        let cases: [(TrustValue, String)] = [
            (.verbatim, "verbatim"),
            (.observed, "observed"),
            (.imported, "imported"),
            (.canonical, "canonical"),
            (.derived, "derived"),
            (.proposed, "proposed"),
            (.ambient, "ambient"),
        ]
        for (value, wireString) in cases {
            let data = try JSONEncoder().encode(value)
            #expect(String(decoding: data, as: UTF8.self) == "\"\(wireString)\"")
            #expect(try JSONDecoder().decode(TrustValue.self, from: data) == value)
            #expect(value.rawValue == wireString)
        }
    }

    @Test("Undeclared trust names do not decode")
    func trustValueUndeclaredNameDoesNotDecode() {
        #expect(TrustValue(rawValue: "unknown") == nil)
        #expect(throws: (any Error).self) {
            try JSONDecoder().decode(TrustValue.self, from: Data("\"trusted\"".utf8))
        }
    }
}
