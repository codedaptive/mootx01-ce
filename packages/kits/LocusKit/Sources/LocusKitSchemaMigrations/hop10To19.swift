import PersistenceKit
import LocusKit

let hop10To19 = Migration(fromVersion: 10, toVersion: 19, operations: [
    .addColumn(table: "container_fingerprints",
               column: .bitmap("operationalAND", default: Int64(-1))),
    .addColumn(table: "drawers", column: .text("subject", nullable: true)),
    .addColumn(table: "drawers", column: .text("subject_pipeline_version", nullable: true)),
    .addColumn(table: "drawers", column: .timestamp("subject_at", nullable: true)),
    .addColumn(table: "kg_facts", column: ColumnDeclaration(
        name: "addedBy", type: .text, nullable: false, defaultValue: .text(""))),
    .addColumn(table: "kg_facts", column: ColumnDeclaration(
        name: "foreignSourceKey", type: .text, nullable: false, defaultValue: .text(""))),
    .addColumn(table: "kg_facts", column: ColumnDeclaration(
        name: "foreignRecordID", type: .text, nullable: false, defaultValue: .text(""))),
    .addIndex(IndexDeclaration(
        name: "idx_drawers_filedAt",
        table: "drawers",
        columns: ["filedAt"])),
    .addColumn(table: "recall_trace", column: .text("door", nullable: true)),
    .addColumn(table: "recall_trace", column: .text("composition", nullable: true)),
    .addColumn(table: "recall_trace", column: .text("laneRanks", nullable: true)),
    .custom(sqlite: LocusKitSchema.encoderModelsDDL, postgresql: LocusKitSchema.encoderModelsDDL),
    .addColumn(table: "drawers", column: .text("ssc_facts", nullable: true)),
])
