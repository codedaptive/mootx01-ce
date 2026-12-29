// SchemaLayoutSignatureTests.swift
//
// Canonical layout-signature coverage (GLK shared-content 1.1, P0).
//
// The signature is the structural identity migration detection keys on —
// it must be deterministic, independent of kitID/version labels, and
// The frozen `expectedSampleSignature` below pins the rendering byte for byte;
// a change to the rendering breaks it.

import Testing
import Foundation
import PersistenceKit

struct SchemaLayoutSignatureTests {

    private func sampleSchema(kitID: String = "SampleKit", version: Int = 3) -> SchemaDeclaration {
        SchemaDeclaration(
            kitID: kitID,
            version: version,
            tables: [
                TableDeclaration(
                    name: "zeta",
                    columns: [.uuid("id"), .text("name", nullable: true)],
                    primaryKey: ["id"]
                ),
                TableDeclaration(
                    name: "alpha",
                    columns: [.uuid("id"), .int("rank")],
                    primaryKey: ["id"],
                    uniqueConstraints: [["rank"]]
                )
            ],
            indices: [
                IndexDeclaration(name: "idx_alpha_rank", table: "alpha", columns: ["rank"])
            ]
        )
    }

    /// Frozen fixture: the rendering must match this text byte for byte.
    private let expectedSampleSignature = """
        table=alpha
          col=id type=uuid null=0 default=- role=-
          col=rank type=int null=0 default=- role=-
          pk=id
          unique=rank
          appendOnly=0 hashable=0
        table=zeta
          col=id type=uuid null=0 default=- role=-
          col=name type=text null=1 default=- role=-
          pk=id
          appendOnly=0 hashable=0
        index=idx_alpha_rank table=alpha cols=rank unique=0

        """

    @Test func signatureMatchesCrossPortFixture() {
        #expect(sampleSchema().layoutSignatureText() == expectedSampleSignature)
    }

    @Test func layoutSignatureCarriesCollationOnlyWhenSet() {
        let table = TableDeclaration(name: "items", columns: [.text("label"), .int("number")],
            primaryKey: ["label"], generatedColumns: [
                GeneratedColumn(name: "generated_label", type: .text, expression: .column("label"))
            ])
        let predicate: StoragePredicate = .eq(Column(table: "items", name: "label"), .text("live"))
        let collated = SchemaDeclaration(kitID: "IndexCollation", version: 1, tables: [table], indices: [
            IndexDeclaration(name: "idx_items_mixed", table: "items", columns: ["label", "number"],
                collation: .byteOrder),
            IndexDeclaration(name: "idx_items_label_live", table: "items", columns: ["label"], unique: true,
                predicate: predicate, collation: .byteOrder),
        ])
        let plain = SchemaDeclaration(kitID: "IndexCollation", version: 1, tables: [table], indices: [
            IndexDeclaration(name: "idx_items_mixed", table: "items", columns: ["label", "number"]),
            IndexDeclaration(name: "idx_items_label_live", table: "items", columns: ["label"], unique: true,
                predicate: predicate),
        ])
        let collatedText = collated.layoutSignatureText()
        #expect(collatedText.contains("index=idx_items_mixed table=items cols=label,number unique=0 collation=byteOrder\n"))
        #expect(collatedText.contains("index=idx_items_label_live table=items cols=label unique=1 collation=byteOrder where=\"label\" = 'live'\n"))
        let plainText = plain.layoutSignatureText()
        #expect(plainText.contains("index=idx_items_mixed table=items cols=label,number unique=0\n"))
        #expect(plainText.contains("index=idx_items_label_live table=items cols=label unique=1 where=\"label\" = 'live'\n"))
        #expect(!plainText.contains(" collation="))
    }

    @Test func signatureExcludesKitIDAndVersion() {
        let a = sampleSchema().layoutSignatureText()
        let b = sampleSchema(kitID: "OtherKit", version: 99).layoutSignatureText()
        #expect(a == b)
    }

    @Test func signatureSortsTablesAndKeepsColumnOrder() {
        let text = sampleSchema().layoutSignatureText()
        let alphaRange = text.range(of: "table=alpha")
        let zetaRange = text.range(of: "table=zeta")
        #expect(alphaRange != nil && zetaRange != nil)
        if let alphaRange, let zetaRange {
            #expect(alphaRange.lowerBound < zetaRange.lowerBound)
        }
        // Column order stays declaration order (id before rank, id before name).
        #expect(text.contains("  col=id type=uuid null=0 default=- role=-\n  col=rank type=int"))
    }

    @Test func digestIsStableAndChangesWithLayout() {
        let base = sampleSchema().layoutSignatureDigest()
        #expect(base == sampleSchema().layoutSignatureDigest())

        var mutatedTables = sampleSchema().tables
        mutatedTables[0] = TableDeclaration(
            name: "zeta",
            columns: [.uuid("id"), .text("name", nullable: false)],
            primaryKey: ["id"]
        )
        let mutated = SchemaDeclaration(
            kitID: "SampleKit", version: 3, tables: mutatedTables,
            indices: sampleSchema().indices)
        #expect(mutated.layoutSignatureDigest() != base)
    }

    @Test func rolesAndFlagsAppearInSignature() {
        let table = TableDeclaration(
            name: "events",
            columns: [.uuid("id"), .createdHlc("created"), .tombstonedHlc("tombstoned")],
            primaryKey: ["id"],
            appendOnly: true,
            hashable: true
        )
        let text = table.layoutSignatureText()
        #expect(text.contains("col=created type=hlc null=0 default=- role=createdHlc"))
        #expect(text.contains("col=tombstoned type=hlc null=1 default=- role=tombstonedHlc"))
        #expect(text.contains("appendOnly=1 hashable=1"))
    }
}
