// DatasetToolsTests+NumericConversion.swift: CSV numeric conversion on filing, read back typed from the dataset store.

import Testing
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP

extension DatasetToolsTests {

    @Test("CSV inference keeps a column FLOAT only when every value parses finite")
    func csvNumericInferenceRequiresFiniteValues() async throws {
        let csv = """
            key,mixed,mixed_inf,finite_float,finite_big,ints,int_with_empty,nonfinite_only
            r1,1.5,2.5,1.5,1e308,9223372036854775807,7,NaN
            r2,nan,inf,,-1e308,-9223372036854775808,,-inf
            r3,,,-2.25,,,,
            """
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "dataset-csv-inference"))
        let rows = try await fileCSVRows(csv, columns: [], kit: kit, handle: handle)

        // A column with any nonfinite or non-numeric value is TEXT as a whole,
        // so its finite cells keep their text too. Empty cells stay null.
        let expected: [(key: String, column: String, value: TypedValue)] = [
            ("r1", "mixed", .text("1.5")),
            ("r2", "mixed", .text("nan")),
            ("r3", "mixed", .null),
            ("r1", "mixed_inf", .text("2.5")),
            ("r2", "mixed_inf", .text("inf")),
            ("r3", "mixed_inf", .null),
            ("r1", "finite_float", .float(1.5)),
            ("r2", "finite_float", .null),
            ("r3", "finite_float", .float(-2.25)),
            ("r1", "finite_big", .float(1e308)),
            ("r2", "finite_big", .float(-1e308)),
            ("r3", "finite_big", .null),
            ("r1", "ints", .int(Int64.max)),
            ("r2", "ints", .int(Int64.min)),
            ("r3", "ints", .null),
            ("r1", "int_with_empty", .int(7)),
            ("r2", "int_with_empty", .null),
            ("r1", "nonfinite_only", .text("NaN")),
            ("r2", "nonfinite_only", .text("-inf")),
            ("r3", "nonfinite_only", .null),
        ]
        for (key, column, value) in expected {
            #expect(rows[key]?[column] == value, "CSV inference, \(key).\(column)")
        }
    }

    @Test("a FLOAT-hinted CSV cell that parses nonfinite stays its original text")
    func csvFloatHintsRetainNonfiniteText() async throws {
        let csv = """
            key,f,g
            r1,1.5,9223372036854775807
            r2,nan,-9223372036854775808
            r3,,
            r4,inf,1e308
            r5,-1e309,0x1p1024
            """
        let kit = GeniusLocusKit()
        let handle = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "dataset-csv-float-hint"))
        let rows = try await fileCSVRows(csv, columns: [
            .object(["name": .string("f"), "type": .string("float")]),
            .object(["name": .string("g"), "type": .string("float")]),
        ], kit: kit, handle: handle)

        let expected: [(key: String, column: String, value: TypedValue)] = [
            ("r1", "f", .float(1.5)),
            ("r1", "g", .float(0x1p63)),
            ("r2", "f", .text("nan")),
            ("r2", "g", .float(-0x1p63)),
            ("r3", "f", .null),
            ("r3", "g", .null),
            ("r4", "f", .text("inf")),
            ("r4", "g", .float(1e308)),
            ("r5", "f", .text("-1e309")),
            ("r5", "g", .text("0x1p1024")),
        ]
        for (key, column, value) in expected {
            #expect(rows[key]?[column] == value, "CSV FLOAT hint, \(key).\(column)")
        }
    }
}
