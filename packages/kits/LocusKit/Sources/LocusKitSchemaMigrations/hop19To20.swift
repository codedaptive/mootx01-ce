import PersistenceKit
import LocusKit

let hop19To20 = Migration(fromVersion: 19, toVersion: 20, operations: [
    .addColumn(table: "kg_facts", column: ColumnDeclaration(
        name: "evidenceQuote", type: .text, nullable: false, defaultValue: .text(""))),
    .addColumn(table: "kg_facts", column: ColumnDeclaration(
        name: "evidenceStart", type: .int, nullable: false, defaultValue: .int(-1))),
    .addColumn(table: "kg_facts", column: ColumnDeclaration(
        name: "evidenceEnd", type: .int, nullable: false, defaultValue: .int(-1))),
    .addColumn(table: "kg_facts", column: ColumnDeclaration(
        name: "evidenceStartUTF8Byte", type: .int, nullable: false, defaultValue: .int(-1))),
    .addColumn(table: "kg_facts", column: ColumnDeclaration(
        name: "evidenceEndUTF8Byte", type: .int, nullable: false, defaultValue: .int(-1))),
    .addColumn(table: "kg_facts", column: ColumnDeclaration(
        name: "sourceDigest", type: .text, nullable: false, defaultValue: .text(""))),
    .addColumn(table: "kg_facts", column: ColumnDeclaration(
        name: "extractorProviderID", type: .text, nullable: false, defaultValue: .text(""))),
    .addColumn(table: "kg_facts", column: ColumnDeclaration(
        name: "extractorModelID", type: .text, nullable: false, defaultValue: .text(""))),
    .addColumn(table: "kg_facts", column: ColumnDeclaration(
        name: "extractorModelVersion", type: .text, nullable: false, defaultValue: .text(""))),
    .addColumn(table: "kg_facts", column: ColumnDeclaration(
        name: "extractionSchemaVersion", type: .text, nullable: false, defaultValue: .text(""))),
    .addColumn(table: "kg_facts", column: ColumnDeclaration(
        name: "searchProjection", type: .text, nullable: false, defaultValue: .text(""))),
    .addColumn(table: "kg_facts", column: ColumnDeclaration(
        name: "searchProjectionVersion", type: .text, nullable: false, defaultValue: .text(""))),
    .custom(sqlite: LocusKitSchema.factExtractorModelsDDL, postgresql: LocusKitSchema.factExtractorModelsDDL),
])
