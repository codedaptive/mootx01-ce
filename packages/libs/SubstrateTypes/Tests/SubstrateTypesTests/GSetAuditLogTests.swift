// GSetAuditLogTests.swift
//
// Per-type suite for GSetAuditLog (grow-only-set CRDT audit log) and the
// AuditEntry tests that stayed with it; AuditEntryTests, AuditVerbTests and
// AuditValueTests hold the rest. Rust-twinned tests use camelCase
// names matching their snake_case counterparts in the Rust `gset/tests.rs`.
// Over 300 lines because every test but one calls the private `makeEntry`
// fixture, which an extension in another file cannot see.

import Foundation
import Testing
@testable import SubstrateTypes

@Suite("GSetAuditLog CRDT")
struct GSetAuditLogTests {

    /// A content-addressed entry whose 32-byte id is filled with one
    /// byte value, mirroring the Rust test helper.
    private func makeEntry(idByte: UInt8, physicalTime: Int64,
                           nodeID: Int32, rowID: UUID) -> AuditEntry {
        AuditEntry(
            id: [UInt8](repeating: idByte, count: 32),
            hlc: HLC(physicalTime: physicalTime, logicalCount: 0, nodeID: nodeID),
            verb: .capture,
            rowID: rowID,
            fieldPath: "test.field",
            beforeValue: nil,
            afterValue: .integer(42))
    }

    @Test func addRejectsIDCollision() throws {
        let row = UUID(uuidString: "00112233-4455-6677-8899-AABBCCDDEEFF")!
        let original = makeEntry(idByte: 1, physicalTime: 1000, nodeID: 1, rowID: row)
        let collision = makeEntry(idByte: 1, physicalTime: 2000, nodeID: 1, rowID: row)
        var log = GSetAuditLog(entries: [original])
        let before = log.entries
        do {
            try log.add(collision)
            Issue.record("Accepted same-id/different-content add")
        } catch {
            #expect(error == GSetAuditLogError.idCollision(id: collision.id))
        }
        #expect(log.entries == before)
    }

    @Test func mergeRejectsIDCollisionAtomically() throws {
        let row = UUID(uuidString: "00112233-4455-6677-8899-AABBCCDDEEFF")!
        let incoming = GSetAuditLog(entries: [
            makeEntry(idByte: 1, physicalTime: 2000, nodeID: 1, rowID: row),
            makeEntry(idByte: 2, physicalTime: 2000, nodeID: 1, rowID: row),
        ])
        // Put the collision last in this store's iteration order, so a
        // check-and-insert loop would expose its partial mutation.
        let collision = try #require(Array(incoming.entries.values).last)
        let original = makeEntry(idByte: collision.id[0], physicalTime: 1000, nodeID: 1, rowID: row)
        var log = GSetAuditLog(entries: [original])
        let before = log.entries
        do {
            try log.merge(incoming)
            Issue.record("Accepted same-id/different-content merge")
        } catch {
            #expect(error == GSetAuditLogError.idCollision(id: collision.id))
        }
        #expect(log.entries == before)
    }

    @Test func decodingRejectsIDCollision() throws {
        let row = UUID(uuidString: "00112233-4455-6677-8899-AABBCCDDEEFF")!
        let original = makeEntry(idByte: 1, physicalTime: 1000, nodeID: 1, rowID: row)
        let collision = makeEntry(idByte: 1, physicalTime: 2000, nodeID: 1, rowID: row)
        let data = try JSONEncoder().encode(["entries": [original, collision]])
        #expect(throws: DecodingError.self) {
            try JSONDecoder().decode(GSetAuditLog.self, from: data)
        }
        let duplicateData = try JSONEncoder().encode(["entries": [original, original]])
        let duplicateLog = try JSONDecoder().decode(GSetAuditLog.self, from: duplicateData)
        #expect(duplicateLog.orderedEntries == [original])
    }

    @Test func serdeRejectsNoncanonicalUuids() throws {
        let canonical = "00112233-4455-6677-8899-AABBCCDDEEFF"
        let expected = try #require(UUID(uuidString: canonical))
        let row = try #require(UUID(uuidString: "00000000-0000-0000-0000-000000000001"))
        let entry = makeEntry(idByte: 1, physicalTime: 1000, nodeID: 1, rowID: row)
        let encodedEntry = try JSONEncoder().encode(entry)
        let entryWire = try #require(
            try JSONSerialization.jsonObject(with: encodedEntry) as? [String: Any])

        for field in ["rowID", "originRowID"] {
            for text in [canonical, canonical.lowercased()] {
                var wire = entryWire
                wire[field] = text
                let json = try JSONSerialization.data(withJSONObject: wire)
                let decoded = try JSONDecoder().decode(AuditEntry.self, from: json)
                let decodedID = field == "rowID" ? decoded.rowID : decoded.originRowID
                #expect(decodedID == expected)
            }
            for text in [
                "00112233-4455-6677-8899-AABBCCDDEEFFg",
                "00112233445566778899AABBCCDDEEFF",
                "0011223-34455-6677-8899-AABBCCDDEEFF",
                "+0112233-4455-6677-8899-AABBCCDDEEFF",
                "00112233-4455-6677-8899-AABBCCDDEEFF0",
                "g0112233-4455-6677-8899-AABBCCDDEEFF",
                "00112233-4455-6677-8899-AABBCCDDEEé",
            ] {
                var wire = entryWire
                wire[field] = text
                let json = try JSONSerialization.data(withJSONObject: wire)
                #expect(throws: (any Error).self, "\(field): \(text)") {
                    try JSONDecoder().decode(AuditEntry.self, from: json)
                }
                let logJSON = try JSONSerialization.data(withJSONObject: ["entries": [wire]])
                #expect(throws: (any Error).self, "\(field): \(text)") {
                    try JSONDecoder().decode(GSetAuditLog.self, from: logJSON)
                }
            }
        }
    }

    /// Pins SPEC § 5.10's exactly-36-bytes rule: a NUL suffix adds bytes, so the string is rejected, not cut at the NUL.
    @Test func serdeRejectsNulSuffixedUuids() throws {
        let canonical = "00112233-4455-6677-8899-AABBCCDDEEFF"
        let expected = try #require(UUID(uuidString: canonical))
        let row = try #require(UUID(uuidString: "00000000-0000-0000-0000-000000000001"))
        let entry = makeEntry(idByte: 1, physicalTime: 1000, nodeID: 1, rowID: row)
        let encodedEntry = try JSONEncoder().encode(entry)
        let entryWire = try #require(
            try JSONSerialization.jsonObject(with: encodedEntry) as? [String: Any])

        for field in ["rowID", "originRowID"] {
            // Positive control: the canonical string alone decodes for this field,
            // so the rejections below are about the suffix.
            var control = entryWire
            control[field] = canonical
            let controlJSON = try JSONSerialization.data(withJSONObject: control)
            let decoded = try JSONDecoder().decode(AuditEntry.self, from: controlJSON)
            let decodedID = field == "rowID" ? decoded.rowID : decoded.originRowID
            #expect(decodedID == expected)

            for text in [
                "00112233-4455-6677-8899-AABBCCDDEEFF\u{0}",
                "00112233-4455-6677-8899-AABBCCDDEEFF\u{0}junk",
            ] {
                var wire = entryWire
                wire[field] = text
                let json = try JSONSerialization.data(withJSONObject: wire)
                #expect(throws: (any Error).self, "\(field): \(text.debugDescription)") {
                    try JSONDecoder().decode(AuditEntry.self, from: json)
                }
                let logJSON = try JSONSerialization.data(withJSONObject: ["entries": [wire]])
                #expect(throws: (any Error).self, "\(field): \(text.debugDescription)") {
                    try JSONDecoder().decode(GSetAuditLog.self, from: logJSON)
                }
            }
        }
    }

    /// Twin of `serde_rejects_wrong_length_ids` in the Rust gset/tests.rs.
    /// SPEC § 5.3: the entry id is a 32-byte content hash, so an id of any other
    /// length must fail to decode, both as a bare AuditEntry and inside a GSetAuditLog.
    @Test func serdeRejectsWrongLengthIds() throws {
        let row = try #require(UUID(uuidString: "00000000-0000-0000-0000-000000000001"))
        let entry = makeEntry(idByte: 1, physicalTime: 1000, nodeID: 1, rowID: row)
        let encodedEntry = try JSONEncoder().encode(entry)
        let entryWire = try #require(
            try JSONSerialization.jsonObject(with: encodedEntry) as? [String: Any])
        // The encoder writes `id` as a JSON array with one number per byte.
        let encodedID = try #require(entryWire["id"] as? [Any])
        #expect(encodedID.count == 32)

        // Positive controls: the 32-byte id decodes at both levels, so the
        // rejections below are about the length alone.
        let controlJSON = try JSONSerialization.data(withJSONObject: entryWire)
        let decoded = try JSONDecoder().decode(AuditEntry.self, from: controlJSON)
        #expect(decoded.id == [UInt8](repeating: 1, count: 32))
        let controlLogJSON = try JSONSerialization.data(withJSONObject: ["entries": [entryWire]])
        let controlLog = try JSONDecoder().decode(GSetAuditLog.self, from: controlLogJSON)
        #expect(controlLog.count == 1)

        for count in [31, 33] {
            var wire = entryWire
            wire["id"] = [Int](repeating: 1, count: count)
            let json = try JSONSerialization.data(withJSONObject: wire)
            #expect(throws: DecodingError.self, "id length \(count)") {
                try JSONDecoder().decode(AuditEntry.self, from: json)
            }
            let logJSON = try JSONSerialization.data(withJSONObject: ["entries": [wire]])
            #expect(throws: DecodingError.self, "id length \(count)") {
                try JSONDecoder().decode(GSetAuditLog.self, from: logJSON)
            }
        }
    }

    @Test func equalHLCEntriesUseIDTieBreak() {
        let row = UUID(uuidString: "00112233-4455-6677-8899-AABBCCDDEEFF")!
        // The pair pins ids 02 then 01; the small permutation also rules out
        // accidental agreement with the store's unspecified iteration order.
        for ids in [[UInt8](1...2), [UInt8](1...16)] {
            let expected = ids.map { makeEntry(idByte: $0, physicalTime: 2000, nodeID: 1, rowID: row) }
            let log = GSetAuditLog(entries: Array(expected.reversed()))
            let cutoff = HLC(physicalTime: 1000, logicalCount: 0, nodeID: 1)
            #expect(log.orderedEntries == expected)
            #expect(log.entries(forRow: row) == expected)
            #expect(log.entries(since: cutoff) == expected)
        }
    }

    @Test func constructorKeepsLastCollidingEntry() {
        let row = UUID(uuidString: "00112233-4455-6677-8899-AABBCCDDEEFF")!
        let first = makeEntry(idByte: 1, physicalTime: 1000, nodeID: 1, rowID: row)
        let last = makeEntry(idByte: 1, physicalTime: 2000, nodeID: 1, rowID: row)
        #expect(GSetAuditLog(entries: [first, last]).orderedEntries == [last])
    }

    @Test("add is idempotent (same content hash dedupes)")
    func addIsIdempotent() throws {
        let row = UUID()
        var log = GSetAuditLog()
        let e = makeEntry(idByte: 0xAA, physicalTime: 1000, nodeID: 1, rowID: row)
        try log.add(e)
        try log.add(e)
        #expect(log.count == 1)
    }

    @Test("merge is commutative")
    func mergeIsCommutative() throws {
        let row = UUID()
        let e1 = makeEntry(idByte: 0x01, physicalTime: 1000, nodeID: 1, rowID: row)
        let e2 = makeEntry(idByte: 0x02, physicalTime: 2000, nodeID: 2, rowID: row)
        let a = GSetAuditLog(entries: [e1])
        let b = GSetAuditLog(entries: [e2])

        var aThenB = a
        try aThenB.merge(b)
        var bThenA = b
        try bThenA.merge(a)

        #expect(aThenB.count == bThenA.count)
        #expect(aThenB.orderedEntries == bThenA.orderedEntries)
    }

    @Test("merge is idempotent")
    func mergeIsIdempotent() throws {
        let e = makeEntry(idByte: 0x05, physicalTime: 1000, nodeID: 1, rowID: UUID())
        var log = GSetAuditLog(entries: [e])
        let copy = log
        try log.merge(copy)
        #expect(log.count == 1)
    }

    @Test("orderedEntries are sorted by HLC")
    func orderedEntriesAreHLCSorted() {
        let row = UUID()
        let e1 = makeEntry(idByte: 0x01, physicalTime: 3000, nodeID: 1, rowID: row)
        let e2 = makeEntry(idByte: 0x02, physicalTime: 1000, nodeID: 1, rowID: row)
        let e3 = makeEntry(idByte: 0x03, physicalTime: 2000, nodeID: 1, rowID: row)
        let log = GSetAuditLog(entries: [e1, e2, e3])
        let ordered = log.orderedEntries
        #expect(ordered[0].hlc.physicalTime == 1000)
        #expect(ordered[1].hlc.physicalTime == 2000)
        #expect(ordered[2].hlc.physicalTime == 3000)
    }

    @Test("entries(since:) excludes the cutoff (strictly greater)")
    func entriesSinceExcludesCutoff() {
        let row = UUID()
        let e1 = makeEntry(idByte: 0x01, physicalTime: 1000, nodeID: 1, rowID: row)
        let e2 = makeEntry(idByte: 0x02, physicalTime: 2000, nodeID: 1, rowID: row)
        let e3 = makeEntry(idByte: 0x03, physicalTime: 3000, nodeID: 1, rowID: row)
        let log = GSetAuditLog(entries: [e1, e2, e3])
        let cutoff = HLC(physicalTime: 2000, logicalCount: 0, nodeID: 1)
        let since = log.entries(since: cutoff)
        #expect(since.count == 1)
        #expect(since[0].hlc.physicalTime == 3000)
    }

    /// Twin of `audit_entry_decodes_explicit_null_optionals` in the Rust gset/tests.rs.
    @Test func auditEntryDecodesExplicitNullOptionals() throws {
        let row = try #require(UUID(uuidString: "00112233-4455-6677-8899-AABBCCDDEEFF"))
        let entry = makeEntry(idByte: 1, physicalTime: 1000, nodeID: 1, rowID: row)
        var wire = try #require(
            try JSONSerialization.jsonObject(with: JSONEncoder().encode(entry)) as? [String: Any])
        for key in ["beforeValue", "afterValue", "originRowID"] { wire[key] = NSNull() }
        let decoded = try JSONDecoder().decode(AuditEntry.self, from: JSONSerialization.data(withJSONObject: wire))
        #expect(decoded.beforeValue == nil)
        #expect(decoded.afterValue == nil)
        #expect(decoded.originRowID == nil)
        let log = try JSONDecoder().decode(
            GSetAuditLog.self, from: JSONSerialization.data(withJSONObject: ["entries": [wire]]))
        #expect(log.count == 1)
    }

    /// Twin of `empty_log_wire_shape` in the Rust gset/tests.rs.
    @Test func emptyLogWireShape() throws {
        let encoder = JSONEncoder()
        encoder.outputFormatting = [.sortedKeys]
        let json = Data(#"{"entries":[]}"#.utf8)
        #expect(try encoder.encode(GSetAuditLog()) == json)
        #expect(try JSONDecoder().decode(GSetAuditLog.self, from: json).count == 0)
    }

    /// Pins the wire order: the serialized `entries` array is sorted by id
    /// byte-lex, whatever order the entries were inserted in.
    @Test func serializedEntriesAreSortedByID() throws {
        let row = UUID(uuidString: "00112233-4455-6677-8899-AABBCCDDEEFF")!
        let eHigh = makeEntry(idByte: 0x03, physicalTime: 1000, nodeID: 1, rowID: row)
        let eLow = makeEntry(idByte: 0x01, physicalTime: 2000, nodeID: 1, rowID: row)
        let eMid = makeEntry(idByte: 0x02, physicalTime: 3000, nodeID: 1, rowID: row)
        let log = GSetAuditLog(entries: [eHigh, eLow, eMid])
        let wire = try #require(
            try JSONSerialization.jsonObject(with: JSONEncoder().encode(log)) as? [String: Any])
        let rawEntries = try #require(wire["entries"] as? [Any])
        let ids: [[UInt8]] = try rawEntries.map { raw in
            let data = try JSONSerialization.data(withJSONObject: raw)
            return try JSONDecoder().decode(AuditEntry.self, from: data).id
        }
        #expect(ids == [[UInt8](repeating: 0x01, count: 32),
                        [UInt8](repeating: 0x02, count: 32),
                        [UInt8](repeating: 0x03, count: 32)])
    }
}
