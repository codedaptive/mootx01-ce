// DatasetToolsTests.swift (AriaMCPIntegrationTests)
//
// The dataset filing tests that read typed rows back from the store: a numeric
// string whose parse is nonfinite keeps its original text, and an INT-hinted
// native double converts exactly below 2^63. The CSV filing tests and the tool
// projection are in Tests/AriaMCPTests/DatasetToolsTests*.swift.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import AriaMCPTestSupport
import ServingLib
@testable import AriaMCP

/// One inline row for the nonfinite and finite conversion vectors.
/// `nil` for `f` or `u` leaves that key absent from the row, so the lower
/// reads it as missing.
private struct NumericRowVector: Sendable {
    let key: String
    let f: JSONValue?
    let u: JSONValue?
    let expectedF: TypedValue
    let expectedU: TypedValue
}

@Suite("Dataset tools", .serialized, .scratchDirectory)
struct DatasetToolsTests {

    @Test("a numeric string whose parse is nonfinite stays its original text, FLOAT-hinted or unhinted")
    func numericStringsRetainNonfiniteText() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openToolsTestEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "dataset-nonfinite-text"))
        // Selected NaN, infinity and overflow spellings, including case variants.
        // The expectation is text whether or not Double accepts a spelling.
        let nonfiniteSpellings = [
            "NaN", "nan", "NAN", "+nan", "-nan",
            "inf", "INF", "+inf", "-inf",
            "infinity", "Infinity", "+Infinity", "-Infinity",
            "1e309", "-1e309", "1e400", "0x1p1024",
        ]
        var vectors = nonfiniteSpellings.map { spelling in
            NumericRowVector(
                key: spelling, f: .string(spelling), u: .string(spelling),
                expectedF: .text(spelling), expectedU: .text(spelling))
        }
        vectors += [
            NumericRowVector(key: "1.5", f: .string("1.5"), u: .string("1.5"),
                             expectedF: .float(1.5), expectedU: .float(1.5)),
            NumericRowVector(key: "1e308", f: .string("1e308"), u: .string("1e308"),
                             expectedF: .float(1e308), expectedU: .float(1e308)),
            NumericRowVector(key: "-1e308", f: .string("-1e308"), u: .string("-1e308"),
                             expectedF: .float(-1e308), expectedU: .float(-1e308)),
            NumericRowVector(key: "42", f: .string("42"), u: .string("42"),
                             expectedF: .float(42), expectedU: .int(42)),
            NumericRowVector(key: "9223372036854775807", f: .string("9223372036854775807"),
                             u: .string("9223372036854775807"),
                             expectedF: .float(0x1p63), expectedU: .int(Int64.max)),
            NumericRowVector(key: "-9223372036854775808", f: .string("-9223372036854775808"),
                             u: .string("-9223372036854775808"),
                             expectedF: .float(-0x1p63), expectedU: .int(Int64.min)),
            NumericRowVector(key: "explicit-null", f: .null, u: .null,
                             expectedF: .null, expectedU: .null),
            NumericRowVector(key: "missing", f: nil, u: nil,
                             expectedF: .null, expectedU: .null),
            NumericRowVector(key: "empty", f: .string(""), u: nil,
                             expectedF: .null, expectedU: .null),
        ]
        let rows: [JSONValue] = vectors.map { vector in
            var object: [String: JSONValue] = ["key": .string(vector.key)]
            object["f"] = vector.f
            object["u"] = vector.u
            return .object(object)
        }

        let filed = try await DatasetTools.directFileDataset(
            arguments: [
                "name": .string("nonfinite-text"),
                "location": .string("tests/dataset"),
                "columns": .array([
                    .object(["name": .string("key"), "type": .string("text")]),
                    .object(["name": .string("f"), "type": .string("float")]),
                    .object(["name": .string("u")]),
                ]),
                "rows": .array(rows),
            ],
            kit: kit, handle: handle, now: Date(timeIntervalSince1970: 1_788_912_000))
        let datasetID = try #require(filed.objectValue?["dataset_id"]?.stringValue)
        let stored = try await storedRowsByKey(kit, handle: handle, datasetID: datasetID)

        for vector in vectors {
            let row = try #require(stored[vector.key], "row \(vector.key) was not stored")
            let probe = "Double(\"\(vector.key)\") = \(String(describing: Double(vector.key)))"
            #expect(row["f"] == vector.expectedF, "FLOAT hint, \(probe)")
            #expect(row["u"] == vector.expectedU, "unhinted inference, \(probe)")
        }
    }

    @Test("an INT-hinted native double converts exactly below 2^63 and stays float at and beyond it")
    func intHintDoubleConversionStaysExactAtInt64Bounds() async throws {
        let twoToSixtyThree: Double = 0x1p63
        let minusTwoToSixtyThree: Double = -0x1p63
        let vectors: [(key: String, value: Double, expected: TypedValue)] = [
            ("min-exact", minusTwoToSixtyThree, .int(Int64.min)),
            ("min-below", minusTwoToSixtyThree.nextDown, .float(minusTwoToSixtyThree.nextDown)),
            ("min-above", minusTwoToSixtyThree.nextUp, .int(-9_223_372_036_854_774_784)),
            ("max-exact", twoToSixtyThree, .float(twoToSixtyThree)),
            ("max-below", twoToSixtyThree.nextDown, .int(9_223_372_036_854_774_784)),
            ("max-above", twoToSixtyThree.nextUp, .float(twoToSixtyThree.nextUp)),
            ("fraction", 1.5, .float(1.5)),
            ("whole", 3.0, .int(3)),
            ("high-out-of-range", 1e19, .float(1e19)),
            ("low-out-of-range", -1e19, .float(-1e19)),
        ]
        let kit = GeniusLocusKit()
        let handle = try await openToolsTestEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "dataset-int-hint-bounds"))
        let rows: [JSONValue] = vectors.map { vector in
            .object(["key": .string(vector.key), "n": .double(vector.value)])
        }

        let filed = try await DatasetTools.directFileDataset(
            arguments: [
                "name": .string("int-hint-bounds"),
                "location": .string("tests/dataset"),
                "columns": .array([
                    .object(["name": .string("key"), "type": .string("text")]),
                    .object(["name": .string("n"), "type": .string("int")]),
                ]),
                "rows": .array(rows),
            ],
            kit: kit, handle: handle, now: Date(timeIntervalSince1970: 1_788_912_000))
        let datasetID = try #require(filed.objectValue?["dataset_id"]?.stringValue)
        let stored = try await storedRowsByKey(kit, handle: handle, datasetID: datasetID)

        for vector in vectors {
            let row = try #require(stored[vector.key], "row \(vector.key) was not stored")
            #expect(row["n"] == vector.expected,
                    "INT hint, \(vector.key): native double \(vector.value)")
        }
    }
}
