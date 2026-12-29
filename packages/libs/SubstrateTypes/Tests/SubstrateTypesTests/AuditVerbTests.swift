// AuditVerbTests.swift

import Foundation
import Testing
@testable import SubstrateTypes

extension GSetAuditLogTests {

    /// Twin of `audit_verb_wire_strings` in the Rust gset/tests.rs.
    @Test func auditVerbWireStrings() throws {
        let cases: [(AuditVerb, String)] = [
            (.capture, "capture"), (.mutate, "mutate"), (.retract, "retract"),
            (.sync, "sync"), (.pair, "pair"), (.unpair, "unpair"), (.derive, "derive"),
            (.decay, "decay"), (.promote, "promote"), (.migrate, "migrate"),
            (.dreamCompact, "dreamCompact"),
        ]
        for (verb, text) in cases {
            let json = Data("\"\(text)\"".utf8)
            #expect(try JSONEncoder().encode(verb) == json)
            #expect(try JSONDecoder().decode(AuditVerb.self, from: json) == verb)
        }
        for text in ["DreamCompact", "dream_compact"] {
            #expect(throws: (any Error).self) {
                try JSONDecoder().decode(AuditVerb.self, from: Data("\"\(text)\"".utf8))
            }
        }
    }
}
