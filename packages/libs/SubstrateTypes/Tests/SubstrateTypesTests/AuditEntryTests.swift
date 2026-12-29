// AuditEntryTests.swift

import Foundation
import Testing
@testable import SubstrateTypes

extension GSetAuditLogTests {

    /// Twin of `audit_entry_optional_fields_wire_shape` in the Rust gset/tests.rs.
    @Test func auditEntryOptionalFieldsWireShape() throws {
        let row = UUID(uuidString: "00112233-4455-6677-8899-AABBCCDDEEFF")!
        let hlc = HLC(physicalTime: 1000, logicalCount: 2, nodeID: 3)
        let absent = AuditEntry(
            id: [UInt8](repeating: 0x01, count: 32), hlc: hlc, verb: .capture,
            rowID: row, fieldPath: "adjective.state", beforeValue: nil,
            afterValue: nil, originRowID: nil)
        let absentWire = try #require(
            try JSONSerialization.jsonObject(with: JSONEncoder().encode(absent)) as? [String: Any])
        #expect(absentWire["beforeValue"] == nil)
        #expect(absentWire["afterValue"] == nil)
        #expect(absentWire["originRowID"] == nil)
        #expect(Set(absentWire.keys) == Set(["id", "hlc", "verb", "rowID", "fieldPath"]))

        let present = AuditEntry(
            id: [UInt8](repeating: 0x01, count: 32), hlc: hlc, verb: .capture,
            rowID: row, fieldPath: "adjective.state", beforeValue: .bitmap(42),
            afterValue: .integer(-1),
            originRowID: UUID(uuidString: "FFEEDDCC-BBAA-9988-7766-554433221100")!)
        let presentWire = try #require(
            try JSONSerialization.jsonObject(with: JSONEncoder().encode(present)) as? [String: Any])
        #expect(Set(presentWire.keys) == Set([
            "id", "hlc", "verb", "rowID", "fieldPath", "beforeValue", "afterValue", "originRowID",
        ]))
        #expect(presentWire["beforeValue"] as? [String: Int] == ["bitmap": 42])
        #expect(presentWire["afterValue"] as? [String: Int] == ["integer": -1])
        #expect(presentWire["originRowID"] as? String == "FFEEDDCC-BBAA-9988-7766-554433221100")
        #expect(presentWire["rowID"] as? String == "00112233-4455-6677-8899-AABBCCDDEEFF")
    }
}
