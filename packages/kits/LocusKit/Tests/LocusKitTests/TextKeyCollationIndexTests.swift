import PersistenceKit
import Testing
@testable import LocusKit

@Suite("Text-key byte-order indices")
struct TextKeyCollationIndexTests {
    private static let expected: [(name: String, table: String, columns: [String])] = [
        ("idx_drawers_span_debt_bytes", "drawers", ["tombstonedAt", "id"]),
        ("idx_kg_facts_vector_debt_bytes", "kg_facts", ["id"]),
        ("idx_kg_facts_vector_holders_bytes", "kg_facts", ["g_state_cluster", "id"]),
        ("idx_drawers_active_id_bytes", "drawers", ["id"]),
    ]

    @Test func byteOrderIndicesAreDeclaredOnLocusKitsOwnTables() {
        #expect(LocusKitSchema.schema.version == 25)
        for expected in Self.expected {
            for declarations in [LocusKitSchema.indices, LocusKitSchema.schema.indices] {
                let matches = declarations.filter { $0.name == expected.name }
                #expect(matches.count == 1, "\(expected.name): \(matches.count) declarations")
                for index in matches {
                    #expect(index.table == expected.table)
                    #expect(index.columns == expected.columns)
                    #expect(index.unique == false)
                    #expect(index.collation == .byteOrder)
                    let tables = LocusKitSchema.schema.tables.filter { $0.name == index.table }
                    #expect(tables.count == 1)
                    for table in tables {
                        let ids = table.columns.filter { $0.name == "id" }
                        #expect(ids.count == 1)
                        for id in ids { #expect(id.type == .text) }
                    }
                }
            }
        }
    }

    @Test func layoutSignatureCarriesByteOrderCollation() {
        let lines = LocusKitSchema.schema.layoutSignatureText().split(separator: "\n").map(String.init)
        let expected = [
            #"index=idx_drawers_span_debt_bytes table=drawers cols=tombstonedAt,id unique=0 collation=byteOrder where=("tombstonedAt" IS NULL AND "content" != '' AND ("operationalBitmap" & 134217728) = 0)"#,
            #"index=idx_kg_facts_vector_debt_bytes table=kg_facts cols=id unique=0 collation=byteOrder where=("g_state_cluster" < 16 AND ("operationalBitmap" & 16384) = 0)"#,
            #"index=idx_kg_facts_vector_holders_bytes table=kg_facts cols=g_state_cluster,id unique=0 collation=byteOrder where=("g_state_cluster" >= 16 AND ("operationalBitmap" & 16384) = 16384)"#,
            #"index=idx_drawers_active_id_bytes table=drawers cols=id unique=0 collation=byteOrder where="tombstonedAt" IS NULL"#,
            #"index=idx_drawers_span_debt_count table=drawers cols=tombstonedAt,operationalBitmap unique=0 where=("tombstonedAt" IS NULL AND "content" != '' AND ("operationalBitmap" & 134217728) = 0)"#,
            #"index=idx_kg_facts_vector_debt_count table=kg_facts cols=g_state_cluster,operationalBitmap unique=0 where=("g_state_cluster" < 16 AND ("operationalBitmap" & 16384) = 0)"#,
        ]
        for line in expected { #expect(lines.contains(line), "missing: \(line)") }
    }

    @Test func replacedIndicesAreNoLongerDeclared() {
        let oldNames = ["idx_drawers_span_debt", "idx_kg_facts_vector_debt", "idx_kg_facts_vector_holders"]
        for name in oldNames {
            #expect(!LocusKitSchema.indices.contains { $0.name == name }, "still declared: \(name)")
            #expect(!LocusKitSchema.schema.indices.contains { $0.name == name }, "still in schema: \(name)")
        }
    }
}
