// AuditValueTests.swift

import Foundation
import Testing
@testable import SubstrateTypes

extension GSetAuditLogTests {

    @Test func auditValueRejectsInvalidTagObjects() {
        for json in ["{\"bitmap\":1,\"integer\":2}", "{\"bitmap\":1,\"foo\":2}", "{\"bitmap\":null}", "{}"] {
            #expect(throws: DecodingError.self, "Accepted \(json)") {
                try JSONDecoder().decode(AuditValue.self, from: Data(json.utf8))
            }
        }
    }

    /// Twin of `audit_value_accepts_single_known_tag` in the Rust gset/tests.rs.
    @Test func auditValueAcceptsSingleKnownTag() throws {
        let cases: [(String, AuditValue)] = [
            ("{\"bitmap\":1}", .bitmap(1)),
            ("{\"string\":\"hello\"}", .string("hello")),
            ("{\"integer\":-1}", .integer(-1)),
            ("{\"fingerprint\":{\"block0\":1,\"block1\":2,\"block2\":3,\"block3\":4}}",
             .fingerprint(Fingerprint256(block0: 1, block1: 2, block2: 3, block3: 4))),
        ]
        for (json, expected) in cases {
            let decoded = try JSONDecoder().decode(AuditValue.self, from: Data(json.utf8))
            #expect(decoded == expected)
            let input = try #require(try JSONSerialization.jsonObject(with: Data(json.utf8)) as? NSDictionary)
            let output = try #require(
                try JSONSerialization.jsonObject(with: JSONEncoder().encode(decoded)) as? NSDictionary)
            #expect(output == input)
        }
    }

    /// Twin of `audit_value_wire_shape` in the Rust gset/tests.rs.
    @Test("AuditValue encodes to the externally-tagged single-key wire shape")
    func auditValueWireShape() throws {
        let encoder = JSONEncoder()
        encoder.outputFormatting = [.sortedKeys]
        let cases: [(AuditValue, String)] = [
            (.bitmap(42), #"{"bitmap":42}"#),
            (.string("hello"), #"{"string":"hello"}"#),
            (.fingerprint(Fingerprint256(block0: 1, block1: 2, block2: 3, block3: 4)),
             #"{"fingerprint":{"block0":1,"block1":2,"block2":3,"block3":4}}"#),
            (.integer(-1), #"{"integer":-1}"#),
        ]
        for (value, json) in cases {
            #expect(try encoder.encode(value) == Data(json.utf8))
        }
        let data = try encoder.encode(AuditValue.integer(-1))
        let back = try JSONDecoder().decode(AuditValue.self, from: data)
        #expect(back == .integer(-1))
    }
}
