// DatasetSignatureTests+TopKAndCanonicalBytes.swift
// DatasetSignatureTests: top-K sketch and canonical value bytes (suite declared in DatasetSignatureTests.swift).

import Testing
import Foundation
import SubstrateKernel
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

extension DatasetSignatureTests {
    // MARK: - Top-K computation

    @Test("computeTopK returns at most K entries")
    func topKCappedAtK() {
        let rows: [StorageRow] = (0..<30).map { i in
            StorageRow(values: ["v": .int(Int64(i))])
        }
        let topK = DatasetSignatureComputer.computeTopK(
            columnName: "v", sampledRows: rows, k: 5
        )
        #expect(topK.count <= 5, "top-K count must not exceed k=5")
    }

    @Test("computeTopK: most frequent value ranks first")
    func topKFrequencyOrdering() {
        // Three occurrences of 42, one occurrence of 99.
        let rows: [StorageRow] = [
            StorageRow(values: ["x": .int(42)]),
            StorageRow(values: ["x": .int(42)]),
            StorageRow(values: ["x": .int(42)]),
            StorageRow(values: ["x": .int(99)]),
        ]
        let topK = DatasetSignatureComputer.computeTopK(
            columnName: "x", sampledRows: rows, k: 10
        )
        #expect(topK.count == 2, "expected exactly 2 distinct values")
        if case .int(let v) = topK.first?.value {
            #expect(v == 42, "most frequent value must rank first in top-K output")
        } else {
            Issue.record("expected .int(42) as first top-K entry")
        }
    }

    @Test("computeTopK: missing column key is silently skipped")
    func topKMissingKeySkipped() {
        let rows: [StorageRow] = [
            StorageRow(values: ["other": .text("x")]),   // no "target" key
            StorageRow(values: ["target": .int(1)]),
        ]
        let topK = DatasetSignatureComputer.computeTopK(
            columnName: "target", sampledRows: rows, k: 10
        )
        #expect(topK.count == 1, "row without the target key must be silently skipped")
    }

    // MARK: - Canonical value bytes spot-checks

    @Test("canonical bytes: null is a single 0x00 byte")
    func canonicalNull() {
        #expect(DatasetSignatureComputer.canonicalValueBytes(.null) == [0x00])
    }

    @Test("canonical bytes: bool true = [0x01, 0x01], false = [0x01, 0x00]")
    func canonicalBool() {
        #expect(DatasetSignatureComputer.canonicalValueBytes(.bool(true))  == [0x01, 0x01])
        #expect(DatasetSignatureComputer.canonicalValueBytes(.bool(false)) == [0x01, 0x00])
    }

    @Test("canonical bytes: int(1) = 0x02 + 8-byte big-endian i64")
    func canonicalInt() {
        let bytes = DatasetSignatureComputer.canonicalValueBytes(.int(1))
        #expect(bytes.count == 9, "tag(1) + i64(8) = 9 bytes")
        #expect(bytes[0] == 0x02, "int tag must be 0x02")
        // i64(1) big-endian: [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01]
        #expect(bytes[8] == 0x01, "last byte of i64(1) big-endian must be 0x01")
        #expect(bytes[1...7].allSatisfy { $0 == 0x00 }, "upper 7 bytes of i64(1) must be 0x00")
    }

    @Test("canonical bytes: int and bitmap use distinct tags (0x02 vs 0x03)")
    func canonicalIntVsBitmapTags() {
        let intBytes    = DatasetSignatureComputer.canonicalValueBytes(.int(7))
        let bitmapBytes = DatasetSignatureComputer.canonicalValueBytes(.bitmap(7))
        #expect(intBytes[0]    == 0x02, "int tag must be 0x02")
        #expect(bitmapBytes[0] == 0x03, "bitmap tag must be 0x03")
        #expect(intBytes != bitmapBytes, "int(7) and bitmap(7) must have different canonical bytes")
    }

    @Test("canonical bytes: float(1.0) = 0x04 + 0x3FF0000000000000 big-endian")
    func canonicalFloat() {
        // 1.0 in f64 has bit-pattern 0x3FF0000000000000.
        let bytes = DatasetSignatureComputer.canonicalValueBytes(.float(1.0))
        #expect(bytes.count == 9, "tag(1) + u64(8) = 9 bytes")
        #expect(bytes[0] == 0x04, "float tag must be 0x04")
        #expect(bytes[1] == 0x3F, "first byte of f64(1.0) bit-pattern big-endian must be 0x3F")
        #expect(bytes[2] == 0xF0, "second byte of f64(1.0) bit-pattern big-endian must be 0xF0")
    }

    @Test("canonical bytes: text(\"hi\") = [0x05, 0x00, 0x00, 0x00, 0x02, 0x68, 0x69]")
    func canonicalText() {
        let bytes = DatasetSignatureComputer.canonicalValueBytes(.text("hi"))
        #expect(bytes == [0x05, 0x00, 0x00, 0x00, 0x02, 0x68, 0x69])
    }
}
