// RowVerbTests.swift

import Foundation
import Testing
@testable import SubstrateTypes

extension RowStateTests {

    /// Twin of `row_verb_wire_strings` in the Rust row_state/cluster_tests.rs.
    @Test func rowVerbWireStrings() throws {
        let cases: [(RowVerb, String)] = [
            (.capture, "capture"), (.observe, "observe"), (.mutate, "mutate"),
            (.retract, "retract"), (.promote, "promote"), (.reject, "reject"),
            (.supersede, "supersede"), (.decay, "decay"), (.expire, "expire"),
            (.contest, "contest"), (.resolveContest, "resolveContest"), (.tombstone, "tombstone"),
        ]
        for (verb, text) in cases {
            let json = Data("\"\(text)\"".utf8)
            #expect(try JSONEncoder().encode(verb) == json)
            #expect(try JSONDecoder().decode(RowVerb.self, from: json) == verb)
        }
        #expect(throws: (any Error).self) {
            try JSONDecoder().decode(RowVerb.self, from: Data(#""ResolveContest""#.utf8))
        }
    }
}
