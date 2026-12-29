// FederationJSONConformanceTests.swift
//
// Golden JSON vector tests verifying the cross-port wire contract.
// These tests use handwritten JSON literals and inspect selected decoded
// Swift fields or key presence; they do not invoke the Rust port directly
// or compare Swift output against Rust bytes byte-for-byte.

import Testing
import Foundation
import SubstrateTypes
import ConvergenceKit

@Suite("Federation JSON conformance")
struct FederationJSONConformanceTests {

    // MARK: - PackedHLC

    /// Golden JSON for PackedHLC. Field names are camelCase with
    /// "nodeID" (capital D), matching the Rust serde rename.
    @Test("PackedHLC encodes camelCase field names")
    func packedHLCFieldNames() throws {
        let hlc = PackedHLC(HLC(physicalTime: 1000, logicalCount: 5, nodeID: 3))
        let json = try JSONEncoder().encode(hlc)
        let dict = try JSONSerialization.jsonObject(with: json) as! [String: Any]
        #expect(dict.keys.contains("physicalTime"))
        #expect(dict.keys.contains("logicalCount"))
        #expect(dict.keys.contains("nodeID"))
        #expect(!dict.keys.contains("physical_time"))
        #expect(!dict.keys.contains("node_id"))
    }

    /// Decode the exact JSON that Rust produces for PackedHLC.
    @Test("PackedHLC decodes Rust golden JSON")
    func packedHLCDecodeRustGolden() throws {
        let golden = """
        {"physicalTime":1000,"logicalCount":5,"nodeID":3}
        """
        let hlc = try JSONDecoder().decode(PackedHLC.self, from: Data(golden.utf8))
        #expect(hlc.physicalTime == 1000)
        #expect(hlc.logicalCount == 5)
        #expect(hlc.nodeID == 3)
    }

    // MARK: - SyncRecord

    /// Golden JSON for SyncRecord. All field names are camelCase.
    @Test("SyncRecord encodes camelCase field names")
    func syncRecordFieldNames() throws {
        let uuid = UUID(uuidString: "E621E1F8-C36C-495A-93FC-0C247A3E6E5F")!
        let record = SyncRecord(
            table: "drawers",
            event: .insert,
            rowKey: uuid,
            values: nil,
            hlc: PackedHLC(HLC(physicalTime: 100, logicalCount: 0, nodeID: 1)),
            schemaVersion: 1,
            kitID: "TestKit"
        )
        let json = try JSONEncoder().encode(record)
        let dict = try JSONSerialization.jsonObject(with: json) as! [String: Any]
        #expect(dict.keys.contains("rowKey"))
        #expect(dict.keys.contains("schemaVersion"))
        #expect(dict.keys.contains("kitID"))
        #expect(!dict.keys.contains("row_key"))
        #expect(!dict.keys.contains("schema_version"))
        #expect(!dict.keys.contains("kit_id"))
    }

    /// Decode the exact JSON that Rust produces for a SyncRecord.
    @Test("SyncRecord decodes Rust golden JSON")
    func syncRecordDecodeRustGolden() throws {
        let golden = """
        {"table":"drawers","event":"insert","rowKey":"e621e1f8-c36c-495a-93fc-0c247a3e6e5f","values":null,"hlc":{"physicalTime":100,"logicalCount":0,"nodeID":1},"schemaVersion":1,"kitID":"TestKit"}
        """
        let record = try JSONDecoder().decode(SyncRecord.self, from: Data(golden.utf8))
        #expect(record.table == "drawers")
        #expect(record.event == .insert)
        #expect(record.schemaVersion == 1)
        #expect(record.kitID == "TestKit")
        #expect(record.hlc.physicalTime == 100)
        #expect(record.hlc.nodeID == 1)
    }

    /// Full SyncRecord with values: decode Rust golden JSON.
    @Test("SyncRecord with SyncValueMap decodes Rust golden JSON")
    func syncRecordWithValuesDecodeRustGolden() throws {
        let golden = """
        {"table":"drawers","event":"insert","rowKey":"e621e1f8-c36c-495a-93fc-0c247a3e6e5f","values":{"entries":{"name":{"kind":"text","payload":"test"},"flags":{"kind":"bitmap","payload":7}}},"hlc":{"physicalTime":100,"logicalCount":0,"nodeID":1},"schemaVersion":1,"kitID":"TestKit"}
        """
        let record = try JSONDecoder().decode(SyncRecord.self, from: Data(golden.utf8))
        #expect(record.table == "drawers")
        let values = record.values?.asTypedValues
        #expect(values?["name"] == .text("test"))
        #expect(values?["flags"] == .bitmap(7))
    }

    // MARK: - SyncedTable
    //
    // SyncManifest is not Codable: it carries postApplyIntegrityHook, a closure
    // that cannot be serialised. It is local configuration and never travels
    // over the wire. The wire contract for the manifest's nested data is tested
    // through SyncedTable, which is Codable.

    @Test("SyncedTable encodes camelCase field names matching Rust serde_rename_all = camelCase")
    func syncedTableFieldNames() throws {
        let table = SyncedTable(name: "drawers", primaryKeyColumn: "row_id")
        let json = try JSONEncoder().encode(table)
        let dict = try JSONSerialization.jsonObject(with: json) as! [String: Any]
        #expect(dict.keys.contains("primaryKeyColumn"))
        #expect(dict.keys.contains("conflictPolicy"))
        #expect(!dict.keys.contains("primary_key_column"))
        #expect(!dict.keys.contains("conflict_policy"))
    }

    /// Decode the exact JSON that Rust produces for a SyncedTable.
    @Test("SyncedTable decodes Rust golden JSON")
    func syncedTableDecodeRustGolden() throws {
        let golden = """
        {"name":"drawers","direction":"bidirectional","primaryKeyColumn":"row_id","conflictPolicy":"lastWriterWinsByHLC"}
        """
        let table = try JSONDecoder().decode(SyncedTable.self, from: Data(golden.utf8))
        #expect(table.name == "drawers")
        #expect(table.primaryKeyColumn == "row_id")
        #expect(table.conflictPolicy == .lastWriterWinsByHLC)
        #expect(table.direction == .bidirectional)
    }
}
