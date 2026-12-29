// AsOfTemporalFilterTests.swift
//
// Verifies the ColumnRole metadata a table declaration carries:
// which columns hold the created and tombstoned HLCs, whether the
// table supports the as-of filter, and the nullability of the
// createdHlc and tombstonedHlc column conveniences.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit

struct AsOfTemporalFilterTests {

    func makeTemporalSchema() -> SchemaDeclaration {
        SchemaDeclaration(
            kitID: "TemporalTestKit",
            version: 1,
            tables: [
                TableDeclaration(
                    name: "nodes",
                    columns: [
                        .uuid("node_id"),
                        .text("payload"),
                        .createdHlc("created_hlc"),
                        .tombstonedHlc("tombstoned_hlc")
                    ],
                    primaryKey: ["node_id"]
                )
            ]
        )
    }

    // MARK: - Schema metadata tests

    @Test func columnRoleCreatedHlcIsSet() {
        let schema = makeTemporalSchema()
        let table = schema.tables[0]
        #expect(table.createdHlcColumn == "created_hlc")
    }

    @Test func columnRoleTombstonedHlcIsSet() {
        let schema = makeTemporalSchema()
        let table = schema.tables[0]
        #expect(table.tombstonedHlcColumn == "tombstoned_hlc")
    }

    @Test func supportsAsOfFilterIsTrue() {
        let schema = makeTemporalSchema()
        #expect(schema.tables[0].supportsAsOfFilter)
    }

    @Test func tableWithoutRolesDoesNotSupportAsOf() {
        let schema = SchemaDeclaration(
            kitID: "PlainKit",
            version: 1,
            tables: [
                TableDeclaration(
                    name: "plain",
                    columns: [
                        .uuid("id"),
                        .hlc("some_hlc")
                    ],
                    primaryKey: ["id"]
                )
            ]
        )
        #expect(!schema.tables[0].supportsAsOfFilter)
        #expect(schema.tables[0].createdHlcColumn == nil)
    }

    @Test func createdHlcConvenienceIsNotNullable() {
        let col = ColumnDeclaration.createdHlc("c")
        #expect(col.role == .createdHlc)
        #expect(!col.nullable)
        #expect(col.type == .hlc)
    }

    @Test func tombstonedHlcConvenienceIsNullable() {
        let col = ColumnDeclaration.tombstonedHlc("t")
        #expect(col.role == .tombstonedHlc)
        #expect(col.nullable)
        #expect(col.type == .hlc)
    }
}
