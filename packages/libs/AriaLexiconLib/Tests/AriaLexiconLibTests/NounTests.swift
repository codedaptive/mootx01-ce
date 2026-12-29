// NounTests.swift
//
// Per-type peer suite for `Noun` and its `NounRole`: the shape count, the
// primary noun, the role partition, the `NounRole` category set, `Noun`
// rawValue identity, and JSON wire-string round trips for both enums.

import Foundation
import Testing
@testable import AriaLexiconLib

@Suite("Noun")
struct NounTests {

    @Test("There are exactly eight storage shapes, drawer first")
    func shapeCount() {
        #expect(Noun.allCases.count == 8)
        #expect(Noun.allCases.first == .drawer)
    }

    @Test("The drawer is the one noun of the language")
    func drawerIsPrimary() {
        #expect(Noun.primary == .drawer)
        #expect(Noun.drawer.role == .primary)
        #expect(Noun.allCases.filter { $0.role == .primary } == [.drawer])
    }

    @Test("Every non-drawer shape is a rung, structure, or product")
    func nonDrawerShapesHaveRoles() {
        #expect(Noun.kgFact.role == .rung)
        #expect(Noun.vector.role == .rung)
        #expect(Noun.tunnel.role == .structure)
        #expect(Noun.diaryEntry.role == .structure)
        #expect(Noun.association.role == .structure)
        #expect(Noun.proposal.role == .product)
        #expect(Noun.learnedReference.role == .product)
    }

    @Test("The four roles partition the eight shapes 1/2/3/2")
    func rolePartition() {
        let byRole = Dictionary(grouping: Noun.allCases, by: { $0.role })
        #expect(byRole[.primary]?.count == 1)
        #expect(byRole[.rung]?.count == 2)
        #expect(byRole[.structure]?.count == 3)
        #expect(byRole[.product]?.count == 2)
        let total = NounRole.allCases.reduce(0) { $0 + (byRole[$1]?.count ?? 0) }
        #expect(total == Noun.allCases.count)
    }

    @Test("There are four noun roles")
    func roleCategoryCount() {
        #expect(NounRole.allCases.count == 4)
    }

    @Test("Noun encodes to its camelCase wire string in JSON and decodes back")
    func nounWireStringsRoundTrip() throws {
        let cases: [(Noun, String)] = [
            (.drawer, "drawer"),
            (.tunnel, "tunnel"),
            (.kgFact, "kgFact"),
            (.vector, "vector"),
            (.diaryEntry, "diaryEntry"),
            (.proposal, "proposal"),
            (.association, "association"),
            (.learnedReference, "learnedReference"),
        ]
        #expect(cases.map(\.0) == Noun.allCases)
        for (noun, wireString) in cases {
            let data = try JSONEncoder().encode(noun)
            #expect(String(decoding: data, as: UTF8.self) == "\"\(wireString)\"")
            #expect(try JSONDecoder().decode(Noun.self, from: data) == noun)
        }
    }

    @Test("NounRole encodes to its camelCase wire string in JSON and decodes back")
    func nounRoleWireStringsRoundTrip() throws {
        let cases: [(NounRole, String)] = [
            (.primary, "primary"),
            (.rung, "rung"),
            (.structure, "structure"),
            (.product, "product"),
        ]
        #expect(cases.map(\.0) == NounRole.allCases)
        for (role, wireString) in cases {
            let data = try JSONEncoder().encode(role)
            #expect(String(decoding: data, as: UTF8.self) == "\"\(wireString)\"")
            #expect(try JSONDecoder().decode(NounRole.self, from: data) == role)
        }
    }

    @Test("Noun raw values are stable and round-trip")
    func rawValueIdentity() {
        #expect(Noun.drawer.rawValue == "drawer")
        #expect(Noun.kgFact.rawValue == "kgFact")
        #expect(Noun.learnedReference.rawValue == "learnedReference")
        for noun in Noun.allCases {
            #expect(Noun(rawValue: noun.rawValue) == noun)
        }
    }
}
