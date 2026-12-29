// DatasetSortOrderTests.swift
//
// The dataset sort order `datasetSortCompare` (PERSISTENCEKIT_SPEC I-26):
//
// - Fixture Tests/Conformance/dataset_sort_order.tsv. The fixture
//   rows are listed in ascending order; every ordered pair compares as its
//   position says, so the order is strict over the fixture and every
//   permutation sorts back to exactly the fixture order.
// - Type rank across every TypedValue case, and the array rule.

import Foundation
import PersistenceKit
import SubstrateTypes
import Testing

@Suite("Dataset sort order: total, cross-port, NaN last")
struct DatasetSortOrderTests {

    private struct Row { let label: String; let value: TypedValue }

    /// Parse the shared fixture. Values: null "-", int decimal, float as its
    /// 16-hex-digit bit pattern, text as "x" + UTF-8 bytes in hex.
    private func rows() throws -> [Row] {
        let url = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .appendingPathComponent("../Conformance/dataset_sort_order.tsv")
            .standardizedFileURL
        let text = try String(contentsOf: url, encoding: .utf8)
        return try text.split(whereSeparator: \.isNewline).compactMap { line in
            guard !line.hasPrefix("#") else { return nil }
            let f = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
            try #require(f.count == 3)
            let value: TypedValue
            switch f[1] {
            case "null": value = .null
            case "int": value = .int(try #require(Int64(f[2])))
            case "float": value = .float(Double(bitPattern: try #require(UInt64(f[2], radix: 16))))
            case "text":
                let hex = Array(f[2].dropFirst().utf8)
                var bytes: [UInt8] = []
                var i = 0
                while i < hex.count {
                    bytes.append(try #require(UInt8(String(decoding: hex[i..<i + 2], as: UTF8.self), radix: 16)))
                    i += 2
                }
                value = .text(String(decoding: bytes, as: UTF8.self))
            default:
                Issue.record("unknown fixture type \(f[1])")
                return nil
            }
            return Row(label: f[0], value: value)
        }
    }

    @Test func everyFixturePairComparesByPosition() throws {
        let fixture = try rows()
        #expect(fixture.count == 34)
        for (i, a) in fixture.enumerated() {
            for (j, b) in fixture.enumerated() {
                let expected = i < j ? -1 : (i > j ? 1 : 0)
                #expect(datasetSortCompare(a.value, b.value) == expected,
                        "\(a.label) vs \(b.label)")
            }
        }
    }

    @Test func permutationsSortToTheFixtureOrder() throws {
        let fixture = try rows()
        let labels = fixture.map(\.label)
        // Reversed, and a fixed stride permutation (7 is coprime with 34).
        let reversed = Array(fixture.reversed())
        let strided = (0..<fixture.count).map { fixture[($0 * 7) % fixture.count] }
        for input in [reversed, strided] {
            let sorted = input.sorted { datasetSortCompare($0.value, $1.value) < 0 }
            #expect(sorted.map(\.label) == labels)
        }
    }

    @Test func typeRankFollowsDeclarationOrderWithIntAndFloatSharingOneRank() {
        let hlc = HLC(physicalTime: 1, logicalCount: 0, nodeID: 0)
        let fp = Fingerprint256(block0: 0, block1: 0, block2: 0, block3: 0)
        let ascending: [TypedValue] = [
            .null, .bool(false), .bool(true),
            .float(-.infinity), .int(0), .float(.nan),
            .bitmap(Int64.min), .bitmap(0),
            .text(""), .blob(Data()), .uuid(UUID(uuid: (0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0))),
            .timestamp(Date(timeIntervalSince1970: 0)), .json(Data()), .hlc(hlc), .fingerprint(fp),
            .array([]),
        ]
        for (i, a) in ascending.enumerated() {
            for (j, b) in ascending.enumerated() {
                #expect(datasetSortCompare(a, b) == (i < j ? -1 : (i > j ? 1 : 0)), "\(i) vs \(j)")
            }
        }
    }

    @Test func arraysCompareElementwiseThenByLength() {
        #expect(datasetSortCompare(.array([.int(1)]), .array([.int(1), .int(0)])) == -1)
        #expect(datasetSortCompare(.array([.int(2)]), .array([.int(1), .int(9)])) == 1)
        #expect(datasetSortCompare(.array([.text("a")]), .array([.int(9)])) == 1)
        #expect(datasetSortCompare(.array([.float(.nan)]), .array([.float(.infinity)])) == 1)
        #expect(datasetSortCompare(.array([.int(1)]), .array([.float(1)])) == -1)
    }
}
