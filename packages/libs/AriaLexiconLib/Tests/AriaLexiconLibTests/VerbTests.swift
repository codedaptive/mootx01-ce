// VerbTests.swift
//
// Per-type peer suite for `Verb` and its `Flow` (spec invariant I-7: the verb
// count is fixed at nine): declaration-order identity of the nine verbs, the
// flow partition counts, the `Flow` category set, `Verb` rawValue identity,
// and JSON wire-string round trips for both enums.

import Foundation
import Testing
@testable import AriaLexiconLib

@Suite("Verb")
struct VerbTests {

    @Test("The verb count is fixed at nine (I-7)")
    func verbCountIsNine() {
        #expect(Verb.allCases.count == 9)
    }

    @Test("The nine verbs are in canonical declaration order")
    func verbDeclarationOrder() {
        #expect(Verb.allCases == [
            .capture, .reanchor, .mutate, .withdraw, .expunge,
            .recall, .propose, .associate, .learn,
        ])
    }

    @Test("Verb flows partition the nine verbs as the spec defines")
    func verbFlowsPartition() {
        let caller = Verb.allCases.filter { $0.flow == .callerDriven }
        let substrate = Verb.allCases.filter { $0.flow == .substrateDriven }
        let grounding = Verb.allCases.filter { $0.flow == .groundingDriven }
        #expect(Set(caller) == [.capture, .reanchor, .mutate, .withdraw, .expunge, .recall])
        #expect(Set(substrate) == [.propose, .associate])
        #expect(Set(grounding) == [.learn])
        #expect(caller.count + substrate.count + grounding.count == 9)
    }

    @Test("The three flows partition the nine verbs 6/2/1")
    func flowPartitionCounts() {
        let byFlow = Dictionary(grouping: Verb.allCases, by: { $0.flow })
        #expect(byFlow[.callerDriven]?.count == 6)
        #expect(byFlow[.substrateDriven]?.count == 2)
        #expect(byFlow[.groundingDriven]?.count == 1)
        let total = Flow.allCases.reduce(0) { $0 + (byFlow[$1]?.count ?? 0) }
        #expect(total == Verb.allCases.count)
    }

    @Test("There are three flows")
    func flowCount() {
        #expect(Flow.allCases.count == 3)
    }

    @Test("Verb encodes to its camelCase wire string in JSON and decodes back")
    func verbWireStringsRoundTrip() throws {
        let cases: [(Verb, String)] = [
            (.capture, "capture"),
            (.reanchor, "reanchor"),
            (.mutate, "mutate"),
            (.withdraw, "withdraw"),
            (.expunge, "expunge"),
            (.recall, "recall"),
            (.propose, "propose"),
            (.associate, "associate"),
            (.learn, "learn"),
        ]
        #expect(cases.map(\.0) == Verb.allCases)
        for (verb, wireString) in cases {
            let data = try JSONEncoder().encode(verb)
            #expect(String(decoding: data, as: UTF8.self) == "\"\(wireString)\"")
            #expect(try JSONDecoder().decode(Verb.self, from: data) == verb)
        }
    }

    @Test("Flow encodes to its camelCase wire string in JSON and decodes back")
    func flowWireStringsRoundTrip() throws {
        let cases: [(Flow, String)] = [
            (.callerDriven, "callerDriven"),
            (.substrateDriven, "substrateDriven"),
            (.groundingDriven, "groundingDriven"),
        ]
        #expect(cases.map(\.0) == Flow.allCases)
        for (flow, wireString) in cases {
            let data = try JSONEncoder().encode(flow)
            #expect(String(decoding: data, as: UTF8.self) == "\"\(wireString)\"")
            #expect(try JSONDecoder().decode(Flow.self, from: data) == flow)
        }
    }

    @Test("Verb raw values are stable and round-trip")
    func rawValueIdentity() {
        #expect(Verb.capture.rawValue == "capture")
        #expect(Verb.reanchor.rawValue == "reanchor")
        #expect(Verb.associate.rawValue == "associate")
        for verb in Verb.allCases {
            #expect(Verb(rawValue: verb.rawValue) == verb)
        }
    }
}
