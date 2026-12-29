import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
@testable import LocusKit

extension SchemaUpgradeTests {

    static let schema10 = SchemaDeclaration(
        kitID: "LocusKit",
        version: 10,
        tables: [
            TableDeclaration(name: "drawers", columns: [
                .text("id"), .text("content"), .text("parent_node_id"),
                .text("sourceFile", nullable: true), .int("chunkIndex", nullable: true),
                .text("addedBy"), .timestamp("filedAt"), .timestamp("eventTime", nullable: true),
                .text("embeddingModelID"), .timestamp("tombstonedAt", nullable: true),
                .text("removedByBatch", nullable: true),
                .bitmap("provenance"), .bitmap("adjectiveBitmap"), .bitmap("operationalBitmap"),
                ColumnDeclaration(name: "lineageID", type: .text, nullable: false, defaultValue: .text("")),
                ColumnDeclaration(name: "udcCode", type: .text, nullable: false, defaultValue: .text("")),
                .text("udcFacets", nullable: true), .text("wikidataQID", nullable: true),
                .text("wikidataQidsSecondary", nullable: true), .json("ext", nullable: true),
                .text("keyID", nullable: true), .blob("content_hash", nullable: true),
                .blob("content_fingerprint", nullable: true),
            ], primaryKey: ["id"],
            generatedColumns: [
                GeneratedColumn(
                    name: "g_state_cluster",
                    type: .int,
                    expression: .bitAnd(.column("adjectiveBitmap"), .literal(0x3F))
                ),
                GeneratedColumn(
                    name: "g_provenance_source",
                    type: .int,
                    expression: .bitAnd(.column("provenance"), .literal(0xF))
                ),
                GeneratedColumn(
                    name: "g_provenance_confirmation",
                    type: .int,
                    expression: .bitAnd(.shiftRight(.column("provenance"), 4), .literal(0x7))
                ),
                GeneratedColumn(
                    name: "g_operational_channel",
                    type: .int,
                    expression: .bitAnd(.column("operationalBitmap"), .literal(0xF))
                ),
            ]),
            TableDeclaration(name: "kg_facts", columns: [
                .text("id"), .text("subject"), .text("predicate"), .text("object"),
                .text("sourceDrawerID"), .bitmap("adjectiveBitmap"), .bitmap("operationalBitmap"),
                .bitmap("provenanceBitmap"), .timestamp("filedAt"), .json("ext", nullable: true),
            ], primaryKey: ["id"],
            generatedColumns: [
                GeneratedColumn(
                    name: "g_state_cluster",
                    type: .int,
                    expression: .bitAnd(.column("adjectiveBitmap"), .literal(0x3F))
                ),
            ]),
            TableDeclaration(name: "container_fingerprints", columns: [
                .text("wing"), .text("room"), .bitmap("adjectiveOR"), .bitmap("operationalOR"),
                .bitmap("provenanceOR"), .timestamp("updatedAt"),
            ], primaryKey: ["wing", "room"]),
        ]
    )

    static let schema19 = SchemaDeclaration(
        kitID: "LocusKit",
        version: 19,
        tables: [
            TableDeclaration(name: "drawers", columns: [
                .text("id"), .text("content"), .text("parent_node_id"),
                .text("sourceFile", nullable: true), .int("chunkIndex", nullable: true),
                .text("addedBy"), .timestamp("filedAt"), .timestamp("eventTime", nullable: true),
                .text("embeddingModelID"), .timestamp("tombstonedAt", nullable: true),
                .text("removedByBatch", nullable: true),
                .bitmap("provenance"), .bitmap("adjectiveBitmap"), .bitmap("operationalBitmap"),
                ColumnDeclaration(name: "lineageID", type: .text, nullable: false, defaultValue: .text("")),
                ColumnDeclaration(name: "udcCode", type: .text, nullable: false, defaultValue: .text("")),
                .text("udcFacets", nullable: true), .text("wikidataQID", nullable: true),
                .text("wikidataQidsSecondary", nullable: true), .json("ext", nullable: true),
                .text("keyID", nullable: true), .blob("content_hash", nullable: true),
                .blob("content_fingerprint", nullable: true),
                .text("subject", nullable: true),
                .text("subject_pipeline_version", nullable: true),
                .timestamp("subject_at", nullable: true),
                .text("ssc_facts", nullable: true),
            ], primaryKey: ["id"],
            generatedColumns: [
                GeneratedColumn(
                    name: "g_state_cluster",
                    type: .int,
                    expression: .bitAnd(.column("adjectiveBitmap"), .literal(0x3F))
                ),
                GeneratedColumn(
                    name: "g_provenance_source",
                    type: .int,
                    expression: .bitAnd(.column("provenance"), .literal(0xF))
                ),
                GeneratedColumn(
                    name: "g_provenance_confirmation",
                    type: .int,
                    expression: .bitAnd(.shiftRight(.column("provenance"), 4), .literal(0x7))
                ),
                GeneratedColumn(
                    name: "g_operational_channel",
                    type: .int,
                    expression: .bitAnd(.column("operationalBitmap"), .literal(0xF))
                ),
            ]),
            TableDeclaration(name: "kg_facts", columns: [
                .text("id"), .text("subject"), .text("predicate"), .text("object"),
                .text("sourceDrawerID"), .bitmap("adjectiveBitmap"), .bitmap("operationalBitmap"),
                .bitmap("provenanceBitmap"), .timestamp("filedAt"), .json("ext", nullable: true),
                ColumnDeclaration(name: "addedBy", type: .text, nullable: false, defaultValue: .text("")),
                ColumnDeclaration(name: "foreignSourceKey", type: .text, nullable: false, defaultValue: .text("")),
                ColumnDeclaration(name: "foreignRecordID", type: .text, nullable: false, defaultValue: .text("")),
            ], primaryKey: ["id"],
            generatedColumns: [
                GeneratedColumn(
                    name: "g_state_cluster",
                    type: .int,
                    expression: .bitAnd(.column("adjectiveBitmap"), .literal(0x3F))
                ),
            ]),
        ]
    )
}
