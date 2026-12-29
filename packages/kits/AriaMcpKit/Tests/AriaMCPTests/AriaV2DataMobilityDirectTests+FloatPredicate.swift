// AriaV2DataMobilityDirectTests+FloatPredicate.swift: a live FLOAT predicate compares integer operands exactly.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import Testing
import VaultKit
import AriaMCPTestSupport
import ServingLib
@testable import AriaMCP

extension AriaV2DataMobilityDirectTests {
    /// A live FLOAT predicate compares an admitted integer operand exactly. Stored
    /// values are doubles. Each integer operand is checked against its neighbours,
    /// so a rounded operand (2^53+1 becomes 2^53) changes a row set.
    ///
    /// SQLite, not InMemory: the in-memory comparison would confound the boundary.
    @Test("a live FLOAT predicate compares an integer operand exactly, never through Double")
    func floatPredicateIntegerOperandsStayExact() async throws {
        let dir = ScratchDirectory.active
            .appendingPathComponent("float-predicate-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "aria-v2-float-predicate-exact")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: dir.appendingPathComponent("estate.sqlite"), busyTimeout: 5.0)))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
        let handle = try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: pinnedCaptureInstant)

        let twoToSixtyThree: Double = 0x1p63
        let filed = try await DatasetTools.directFileDataset(
            arguments: [
                "name": .string("float-exactness"),
                "location": .string("tests/dataset"),
                "columns": .array([
                    .object(["name": .string("label"), "type": .string("text")]),
                    .object(["name": .string("v"), "type": .string("float")]),
                ]),
                "rows": .array([
                    .object(["label": .string("minus-2-63"), "v": .double(-twoToSixtyThree)]),
                    .object(["label": .string("2-53-minus-1"), "v": .double(9_007_199_254_740_991)]),
                    .object(["label": .string("2-53"), "v": .double(9_007_199_254_740_992)]),
                    .object(["label": .string("2-53-plus-2"), "v": .double(9_007_199_254_740_994)]),
                    .object(["label": .string("2-63-below"), "v": .double(twoToSixtyThree.nextDown)]),
                    .object(["label": .string("2-63"), "v": .double(twoToSixtyThree)]),
                    .object(["label": .string("2-63-above"), "v": .double(twoToSixtyThree.nextUp)]),
                ]),
            ],
            kit: kit, handle: handle, now: Date(timeIntervalSince1970: 1_788_912_000))
        let datasetID = try #require(filed.objectValue?["dataset_id"]?.stringValue)

        func matchingLabels(_ op: String, _ operand: JSONValue) async throws -> [String] {
            let result = try await DatasetTools.directDatasetQuery(
                arguments: [
                    "id": .string(datasetID),
                    "where": .object(["col": .string("v"), "op": .string(op), "val": operand]),
                    "columns": .array([.string("label")]),
                ],
                kit: kit, handle: handle)
            let rows = result.objectValue?["rows"]?.arrayValue ?? []
            return rows.compactMap { $0.objectValue?["label"]?.stringValue }.sorted()
        }

        let all = ["2-53", "2-53-minus-1", "2-53-plus-2", "2-63", "2-63-above", "2-63-below", "minus-2-63"]
        let vectors: [FloatOperandVector] = [
            // 2^53+1 is not a Double. Rounded, it becomes 2^53.
            .init("eq 2^53+1 integer", "eq", .integer(9_007_199_254_740_993), []),
            .init("neq 2^53+1 integer", "neq", .integer(9_007_199_254_740_993), all),
            .init("lt 2^53+1 integer", "lt", .integer(9_007_199_254_740_993),
                  ["minus-2-63", "2-53-minus-1", "2-53"]),
            .init("lte 2^53+1 integer", "lte", .integer(9_007_199_254_740_993),
                  ["minus-2-63", "2-53-minus-1", "2-53"]),
            .init("gt 2^53+1 integer", "gt", .integer(9_007_199_254_740_993),
                  ["2-53-plus-2", "2-63-below", "2-63", "2-63-above"]),
            .init("gte 2^53+1 integer", "gte", .integer(9_007_199_254_740_993),
                  ["2-53-plus-2", "2-63-below", "2-63", "2-63-above"]),
            .init("eq 2^53 integer", "eq", .integer(9_007_199_254_740_992), ["2-53"]),
            .init("lt 2^53 integer", "lt", .integer(9_007_199_254_740_992),
                  ["minus-2-63", "2-53-minus-1"]),
            .init("gte 2^53 integer", "gte", .integer(9_007_199_254_740_992),
                  ["2-53", "2-53-plus-2", "2-63-below", "2-63", "2-63-above"]),
            .init("eq 2^53-1 integer", "eq", .integer(9_007_199_254_740_991), ["2-53-minus-1"]),
            .init("eq 2^53+2 integer", "eq", .integer(9_007_199_254_740_994), ["2-53-plus-2"]),
            .init("eq 2^53+3 integer", "eq", .integer(9_007_199_254_740_995), []),
            .init("lt 2^53+3 integer", "lt", .integer(9_007_199_254_740_995),
                  ["minus-2-63", "2-53-minus-1", "2-53", "2-53-plus-2"]),
            // Int64.max is 2^63-1, not a Double. Rounded, it becomes 2^63.
            .init("eq Int64.max", "eq", .integer(Int64.max), []),
            .init("lte Int64.max", "lte", .integer(Int64.max),
                  ["minus-2-63", "2-53-minus-1", "2-53", "2-53-plus-2", "2-63-below"]),
            .init("gt Int64.max", "gt", .integer(Int64.max), ["2-63", "2-63-above"]),
            .init("eq Int64.min", "eq", .integer(Int64.min), ["minus-2-63"]),
            .init("lt Int64.min", "lt", .integer(Int64.min), []),
            // Int64.min+1 is not a Double. Rounded, it becomes -2^63.
            .init("eq Int64.min+1", "eq", .integer(Int64.min + 1), []),
            .init("lt Int64.min+1", "lt", .integer(Int64.min + 1), ["minus-2-63"]),
            // A Double operand keeps its own value: the float distinction holds.
            .init("eq 2^53 double", "eq", .double(9_007_199_254_740_992), ["2-53"]),
            .init("eq 2^53+2 double", "eq", .double(9_007_199_254_740_994), ["2-53-plus-2"]),
            .init("eq 2^63 double", "eq", .double(twoToSixtyThree), ["2-63"]),
            .init("gt 2^63 double", "gt", .double(twoToSixtyThree), ["2-63-above"]),
        ]
        for vector in vectors {
            let actual = try await matchingLabels(vector.op, vector.operand)
            #expect(actual == vector.expected.sorted(), "\(vector.description): live query returned \(actual)")
        }
    }
}

/// One live FLOAT predicate case: the operator, its operand, and the labels
/// the selected query must return, sorted.
private struct FloatOperandVector {
    let description: String
    let op: String
    let operand: JSONValue
    let expected: [String]

    init(_ description: String, _ op: String, _ operand: JSONValue, _ expected: [String]) {
        self.description = description
        self.op = op
        self.operand = operand
        self.expected = expected
    }
}
