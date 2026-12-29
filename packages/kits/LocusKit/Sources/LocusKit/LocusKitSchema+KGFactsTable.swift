import Foundation
import SubstrateML
import PersistenceKit

extension LocusKitSchema {
    // MARK: - kg_facts
    //
    // KGFact persistence per spec section 4.1. The bitmap columns mirror the in-memory
    // value type's adjective, operational and provenance axes; template_bitmap (v22)
    // records the templates that produced the fact. Same headroom convention.
    static let kgFactsTable = TableDeclaration(
        name: "kg_facts",
        columns: [
            .text("derivation_result_id", nullable: true),
            .text("id"),
            .text("subject"),
            .text("predicate"),
            .text("object"),
            .text("sourceDrawerID"),
            // Provenance columns that are deliberately NOT sourceDrawerID:
            // the filing host identity, and the foreign palace's own key and
            // record id for imported facts. sourceDrawerID carries a local
            // drawer id or "" and nothing else. All three default to "", so a
            // locally-filed, unanchored fact writes empty values in each. The palace
            // re-import dedup signature reads foreignSourceKey.
            .text("addedBy"),
            .text("foreignSourceKey"),
            .text("foreignRecordID"),
            .text("evidenceQuote"),
            ColumnDeclaration(name: "evidenceStart", type: .int, nullable: false, defaultValue: .int(-1)),
            ColumnDeclaration(name: "evidenceEnd", type: .int, nullable: false, defaultValue: .int(-1)),
            ColumnDeclaration(name: "evidenceStartUTF8Byte", type: .int, nullable: false, defaultValue: .int(-1)),
            ColumnDeclaration(name: "evidenceEndUTF8Byte", type: .int, nullable: false, defaultValue: .int(-1)),
            .text("sourceDigest"),
            .text("extractorProviderID"),
            .text("extractorModelID"),
            .text("extractorModelVersion"),
            .text("extractionSchemaVersion"),
            .text("searchProjection"),
            .text("searchProjectionVersion"),
            .bitmap("adjectiveBitmap"),
            .bitmap("operationalBitmap"),
            .bitmap("provenanceBitmap"),
            // v22 (ADR-037): the templates that produced the fact, one
            // permanent bit per template (0–62), 0 = none recorded. The
            // template-to-bit table lives in the template library.
            .bitmap("template_bitmap"),
            .timestamp("filedAt"),
            .json("ext", nullable: true)
        ],
        primaryKey: ["id"],
        generatedColumns: [
            // (adjectiveBitmap & 0x3F), the raw 6-bit RowState. Active kgFact
            // recall filters to the declared RowState Cluster-A raws (0-3,
            // `DeclaredStateRaws.currentlyBelieved`) with an `IN` membership:
            // active/pending/contested/accepted kept, every other raw excluded,
            // including the undeclared raws 4-15 that a `< 16` floor would
            // admit. The field extract is indexed here as on drawers. Cookbook
            // §2.3 6-bit field.
            GeneratedColumn(
                name: "g_state_cluster",
                type: .int,
                expression: .bitAnd(.column("adjectiveBitmap"), .literal(0x3F))
            )
        ]
    )
}
