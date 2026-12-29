// SensitivityCeilingConformanceTests.swift
// One suite, one behaviour (the inbound sensitivity ceiling's shared case list), 215 lines: stays whole under the small-files rule (tests under 300).
//
// The inbound sensitivity ceiling's shared case list (LOCUSKIT_SPEC §
// FACT_SOURCE_REGRADE, Receiver, The ceiling, both ports),
// `Tests/Conformance/sensitivity_ceiling_v1.json`, run against
// `SensitivityFilteredStorage` over SQLite on the six tables that carry
// `adjectiveBitmap`. Every case goes through `insertSync`, `upsertSync` and an
// `insertSync` inside a transaction. The ceiling refuses in the vector's order
// (letter case, type, above the ceiling, unfileable) and a refused row writes
// nothing. The tombstone cases pin the `deleteSync` guard. The vector is shared
// with the Rust port, so both ports refuse the same rows with the same kind of
// refusal. A Swift-only test also checks the ceiling refusal's table and raw
// sensitivity and ceiling; Rust's refusal names no value.

import Foundation
import Testing
@testable import LocusKit
import PersistenceKit
import SubstrateTypes

@Suite("Sensitivity ceiling shared case list", .scratchDirectory)
struct SensitivityCeilingConformanceTests {

    struct Vector: Decodable {
        struct Case: Decodable {
            let name: String
            let ceiling: Int
            let key: String
            let type: String
            let value: Int64
            let expect: String
            let field: String?
            let extraKey: String?
            let extraValue: Int64?
        }
        struct Tombstone: Decodable {
            let name: String
            let ceiling: Int
            let stored: Int64
            let twin: Int64?
            let expect: String
        }
        let format: String
        let tables: [String]
        let cases: [Case]
        let tombstones: [Tombstone]
    }

    static func vector() throws -> Vector {
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
            .deletingLastPathComponent().appendingPathComponent("Conformance/sensitivity_ceiling_v1.json")
        return try JSONDecoder().decode(Vector.self, from: Data(contentsOf: url))
    }

    /// The six tables, shaped only as far as the ceiling and the inbound seam
    /// read them: the seam reads a drawer's stored bits and a fact's source.
    static func probeSchema(_ tables: [String]) -> SchemaDeclaration {
        SchemaDeclaration(kitID: "SensitivityCeilingProbe", version: 1, tables: tables.map { name in
            var columns: [ColumnDeclaration] = [.text("id"), .bitmap("adjectiveBitmap", nullable: true),
                                                .bitmap("operationalBitmap", nullable: true)]
            if name == "kg_facts" { columns.append(.text("sourceDrawerID", nullable: true)) }
            return TableDeclaration(name: name, columns: columns, primaryKey: ["id"])
        })
    }

    /// The case's row: its id and, unless absent, its bitmap under the case's
    /// key in the case's encoding.
    static func row(_ item: Vector.Case, id: String) -> [String: TypedValue] {
        var values: [String: TypedValue] = ["id": .text(id)]
        switch item.type {
        case "bitmap": values[item.key] = .bitmap(item.value)
        case "int": values[item.key] = .int(item.value)
        case "text": values[item.key] = .text(String(item.value))
        case "real": values[item.key] = .float(Double(item.value))
        default: break
        }
        if let extraKey = item.extraKey, let extraValue = item.extraValue { values[extraKey] = .bitmap(extraValue) }
        return values
    }

    /// The vector's name for a refusal, plus the refusal detail when it has one.
    static func refusal(_ error: any Error) -> (kind: String, detail: String) {
        switch error {
        case is SensitivityCeilingError: return ("ceiling", "")
        case StorageError.typeMismatch(let column, _, _) where column == "adjectiveBitmap": return ("type", "")
        case StorageError.constraintViolation(let detail) where detail.contains("letter case"):
            return ("letterCase", detail)
        case StorageError.constraintViolation(let detail): return ("unfileable", detail)
        default: return ("other: \(error)", "")
        }
    }

    @Test("every case is admitted or refused as the shared list says, on all six tables and every write path, and a refused row writes nothing")
    func everyCaseOnEveryTable() async throws {
        let vector = try Self.vector()
        #expect(vector.format == "sensitivity-ceiling-v1")
        #expect(vector.tables.count == 6)
        #expect(vector.cases.count == 27)
        let url = TestStorage.tempURL()
        let base = TestStorage.sqlite(url)
        try await base.open(schema: Self.probeSchema(vector.tables))
        for (index, item) in vector.cases.enumerated() {
            let ceilingTier = try #require(AdjectiveSensitivity(rawValue: item.ceiling), "\(item.name)")
            let ceiling = SensitivityFilteredStorage(wrapping: base, ceiling: ceilingTier, now: TestInstant.clock)
            for table in vector.tables {
                for path in ["insertSync", "upsertSync", "transaction"] {
                    let label = "\(item.name) / \(table) / \(path)"
                    let values = Self.row(item, id: "c\(index)-\(path)")
                    let before = try await base.rowStore.count(table: table, where: nil)
                    do {
                        switch path {
                        case "insertSync": _ = try await ceiling.rowStore.insertSync(table: table, values: values)
                        case "upsertSync":
                            _ = try await ceiling.rowStore.upsertSync(table: table, values: values, conflictColumns: ["id"])
                        default:
                            try await ceiling.transaction(isolation: .serializable) { txn in
                                _ = try await txn.rowStore.insertSync(table: table, values: values)
                            }
                        }
                        #expect(item.expect == "admit", "\(label): admitted")
                        #expect(try await base.rowStore.count(table: table, where: nil) == before + 1, "\(label): written")
                    } catch {
                        let (kind, detail) = Self.refusal(error)
                        #expect(kind == item.expect, "\(label): refused as \(kind)")
                        if let field = item.field {
                            #expect(detail.contains("adjectiveBitmap") && detail.contains(field), "\(label): names the field")
                            // Whole-number tokens only, matching the Rust port's check, so 1 does not match 10.
                            let tokens = detail.split(whereSeparator: { !($0.isASCII && ($0.isNumber || $0 == "-")) })
                            #expect(!tokens.contains(Substring(String(item.value))), "\(label): names no value")
                        }
                        // The variant key sent: the extra key when the case has one.
                        if kind == "letterCase" { #expect(!detail.contains(item.extraKey ?? item.key), "\(label): names no key") }
                        #expect(try await base.rowStore.count(table: table, where: nil) == before, "\(label): nothing written")
                    }
                }
            }
        }
    }

    @Test("a refused row carries its table, sensitivity and ceiling on all six tables and every write path")
    func aRefusedRowCarriesItsTableSensitivityAndCeiling() async throws {
        let vector = try Self.vector()
        #expect(vector.tables.count == 6)
        let base = TestStorage.sqlite(TestStorage.tempURL())
        try await base.open(schema: Self.probeSchema(vector.tables))
        let ceiling = SensitivityFilteredStorage(wrapping: base, ceiling: .elevated, now: TestInstant.clock)
        for table in vector.tables {
            for path in ["insertSync", "upsertSync", "transaction"] {
                let label = "\(table) / \(path)"
                let values: [String: TypedValue] = ["id": .text("\(table)-\(path)"),
                                                     "adjectiveBitmap": .bitmap(32 << 6)]
                do {
                    switch path {
                    case "insertSync": _ = try await ceiling.rowStore.insertSync(table: table, values: values)
                    case "upsertSync":
                        _ = try await ceiling.rowStore.upsertSync(table: table, values: values, conflictColumns: ["id"])
                    default:
                        try await ceiling.transaction(isolation: .serializable) { txn in
                            _ = try await txn.rowStore.insertSync(table: table, values: values)
                        }
                    }
                    Issue.record("\(label): expected a ceiling refusal")
                } catch let error as SensitivityCeilingError {
                    #expect(error.table == table, "\(label): table")
                    #expect(error.sensitivityRaw == 32, "\(label): sensitivity")
                    #expect(error.ceilingRaw == 16, "\(label): ceiling")
                } catch {
                    Issue.record("\(label): unexpected error \(error)")
                }
                #expect(try await base.rowStore.count(table: table, where: nil) == 0, "\(label): nothing written")
            }
        }
    }

    @Test("an inbound tombstone is blocked when any row it matches is above the ceiling here, case twins included, and forwarded otherwise, on all six tables")
    func tombstonesOnEveryTable() async throws {
        let vector = try Self.vector()
        #expect(vector.tombstones.count == 10)
        let url = TestStorage.tempURL()
        let base = TestStorage.sqlite(url)
        try await base.open(schema: Self.probeSchema(vector.tables))
        for (index, item) in vector.tombstones.enumerated() {
            let ceiling = SensitivityFilteredStorage(wrapping: base,
                ceiling: try #require(AdjectiveSensitivity(rawValue: item.ceiling)), now: TestInstant.clock)
            for table in vector.tables {
                let predicate: StoragePredicate
                let held: Int
                if let twin = item.twin {
                    // One UUID held as two rows: lower-case text (the Rust port's
                    // spelling) with `stored`, upper-case with `twin`. The predicate
                    // is an IN over the UUID and both spellings.
                    let key = UUID()
                    _ = try await base.rowStore.insert(table: table,
                        values: ["id": .text(key.uuidString.lowercased()), "adjectiveBitmap": .bitmap(item.stored)])
                    _ = try await base.rowStore.insert(table: table,
                        values: ["id": .text(key.uuidString), "adjectiveBitmap": .bitmap(twin)])
                    predicate = .in(Column(table: table, name: "id"),
                                    [.uuid(key), .text(key.uuidString), .text(key.uuidString.lowercased())])
                    held = 2
                } else {
                    let id = "t\(index)"
                    _ = try await base.rowStore.insert(table: table,
                        values: ["id": .text(id), "adjectiveBitmap": .bitmap(item.stored)])
                    predicate = .eq(Column(table: table, name: "id"), .text(id))
                    held = 1
                }
                let deleted = try await ceiling.rowStore.deleteSync(table: table, where: predicate)
                let left = try await base.rowStore.count(table: table, where: predicate)
                #expect(deleted == (item.expect == "deleted" ? held : 0), "\(item.name) / \(table)")
                #expect(left == (item.expect == "kept" ? held : 0), "\(item.name) / \(table)")
            }
        }
    }
}
