// SensitivityTierCleanupTests+CeilingLetterCaseKeys.swift
//
// The ceiling refuses letter-case keys, part of SensitivityTierCleanupTests.

import Foundation
import Testing
import PersistenceKit
import SubstrateTypes
@testable import LocusKit

extension SensitivityTierCleanupTests {

    // MARK: - The ceiling: letter-case keys (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Receiver, The ceiling (Swift, 3.61.0))

    /// One table per name the ceiling governs that carries `adjectiveBitmap`,
    /// shaped only as far as the probe needs: the ceiling reads no other column.
    private static let probeSchema = SchemaDeclaration(kitID: "TierCleanupProbe", version: 1,
        tables: ["proposals", "associations", "learned_references", "tunnels", "drawers", "kg_facts"].map {
            TableDeclaration(name: $0, columns: [.text("id"), .bitmap("adjectiveBitmap")], primaryKey: ["id"])
        })

    @Test("the ceiling refuses adjectiveBitmap sent under another letter case, or as text or a real number, on proposals, associations, learned_references, tunnels, drawers and kg_facts, and nothing is written; the exact key is gated as before")
    func theCeilingRefusesCaseVariantKeys() async throws {
        let url = TestStorage.tempURL()
        let base = TestStorage.sqlite(url)
        try await base.open(schema: Self.probeSchema)
        let ceiling = SensitivityFilteredStorage(wrapping: base, ceiling: .elevated, now: TestInstant.clock)
        // A secret bitmap the ceiling must refuse. Guards against a case variant
        // of the key passing the ceiling and SQLite storing it under the real column.
        let secret = TypedValue.bitmap(48 << 6)
        for table in ["proposals", "associations", "learned_references", "tunnels", "drawers", "kg_facts"] {
            for variant in ["AdjectiveBitmap", "adjectivebitmap", "ADJECTIVEBITMAP"] {
                let values: [String: TypedValue] = ["id": .text("\(table)-\(variant)"), variant: secret]
                for path in ["insertSync", "upsertSync", "transaction"] {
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
                        Issue.record("\(table) \(variant) \(path): admitted")
                    } catch StorageError.constraintViolation(let detail) {
                        #expect(detail.contains("adjectiveBitmap") && detail.contains("letter case"))
                        #expect(!detail.contains(variant), "names the column, never the key sent")
                    }
                }
            }
            #expect(try await base.rowStore.count(table: table, where: nil) == 0, "\(table): nothing written")
            await #expect(throws: SensitivityCeilingError.self, "\(table): the exact key is still gated") {
                _ = try await ceiling.rowStore.insertSync(table: table,
                    values: ["id": .text("\(table)-exact"), "adjectiveBitmap": secret])
            }
        }
        // An adjectiveBitmap the ceiling cannot read (text or a real number,
        // which SQLite would store as the integer they spell, here secret) is
        // refused on every table too, before the ceiling.
        for table in ["proposals", "associations", "learned_references", "tunnels", "drawers", "kg_facts"] {
            for value in [TypedValue.text("3072"), TypedValue.float(3072)] {
                let values: [String: TypedValue] = ["id": .text("\(table)-typed"), "adjectiveBitmap": value]
                for upsert in [false, true] {
                    do {
                        if upsert {
                            _ = try await ceiling.rowStore.upsertSync(table: table, values: values, conflictColumns: ["id"])
                        } else {
                            _ = try await ceiling.rowStore.insertSync(table: table, values: values)
                        }
                        Issue.record("\(table) \(value): admitted")
                    } catch StorageError.typeMismatch(let column, _, _) {
                        #expect(column == "adjectiveBitmap")
                    }
                }
            }
            #expect(try await base.rowStore.count(table: table, where: nil) == 0, "\(table): nothing written")
        }
        // A normal row under the exact key is admitted. The shared case list
        // (SensitivityCeilingConformanceTests) pins every refusal on every table.
        _ = try await ceiling.rowStore.insertSync(table: "proposals",
            values: ["id": .text("normal"), "adjectiveBitmap": .bitmap(0)])
        #expect(try await base.rowStore.count(table: "proposals", where: nil) == 1)
    }
}
