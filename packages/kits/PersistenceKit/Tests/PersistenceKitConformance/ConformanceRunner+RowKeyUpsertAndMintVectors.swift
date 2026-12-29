// ConformanceRunner+RowKeyUpsertAndMintVectors.swift

import Testing
import Foundation
import PersistenceKit
import SubstrateTypes

extension ConformanceRunner {
    /// V4. An upsert whose values carry the `row_id`: the first writes a new row (a miss), the
    /// second matches it on the conflict target (a hit). Both changes carry the `row_id`.
    /// SQLite and PostgreSQL name the conflict target with `ON CONFLICT`, which needs a unique
    /// index on that column, so these tables carry one. V3 has none, so the two vectors do not
    /// share a table.
    public func noKeyUpsertKeysFromRowId(path: RowKeyFixturePath = .pooled) async throws {
        let key = try #require(UUID(uuidString: rowKeyFixtureRowID))
        let declaredName = "rk_upsert_decl"
        let undeclaredName = "rk_upsert_undecl"
        let index = IndexDeclaration(
            name: "rk_upsert_decl_rid", table: declaredName, columns: ["row_id"], unique: true)
        let undeclaredCreates: [String] = supportsUndeclaredTables ? [
            #"CREATE TABLE "rk_upsert_undecl" ("row_id" TEXT NOT NULL, "name" TEXT NOT NULL, "v" TEXT NOT NULL)"#,
            #"CREATE UNIQUE INDEX "rk_upsert_undecl_rid" ON "rk_upsert_undecl" ("row_id")"#,
        ] : []
        let storage = try await openRowKeyStorage(
            declared: [TableDeclaration(
                name: declaredName, columns: [.text("row_id"), .text("name"), .text("v")], primaryKey: [])],
            indices: [index],
            undeclaredCreates: undeclaredCreates)
        defer { Task { await storage.close() } }
        await assertUpsertKeysFromRowID(storage, table: declaredName, expected: key, path: path)
        if supportsUndeclaredTables {
            await assertUpsertKeysFromRowID(storage, table: undeclaredName, expected: key, path: path)
        }
    }

    /// V5. A `row_id` that does not decode (an Int, the empty text, the text "x", or NULL)
    /// gives the insert a minted key, as S-45 does for a row with no `row_id`. Every backend
    /// records the insert only: an UPDATE or DELETE of that row has no key to deliver, and the
    /// row is still counted (B-11 case 3). InMemory records the insert only as well.
    public func noKeyUndecodableRowIdInsertMintsKey(path: RowKeyFixturePath = .pooled) async throws {
        // Each value gets a column of its own type, because PostgreSQL refuses an Int in a TEXT
        // column. The column is nullable so the NULL value can be stored.
        let shapes: [(label: String, value: TypedValue, column: ColumnDeclaration, sqlType: String)] = [
            ("int", .int(7), .int("row_id", nullable: true), "BIGINT"),
            ("empty", .text(""), .text("row_id", nullable: true), "TEXT"),
            ("x", .text("x"), .text("row_id", nullable: true), "TEXT"),
            ("null", .null, .text("row_id", nullable: true), "TEXT"),
        ]
        let declared = shapes.map { shape in
            TableDeclaration(
                name: "rk_undec_decl_\(shape.label)",
                columns: [shape.column, .text("name"), .text("v")], primaryKey: [])
        }
        let undeclaredCreates: [String] = supportsUndeclaredTables ? shapes.map { shape in
            #"CREATE TABLE "rk_undec_undecl_\#(shape.label)" ("row_id" \#(shape.sqlType), "name" TEXT NOT NULL, "v" TEXT NOT NULL)"#
        } : []
        let storage = try await openRowKeyStorage(declared: declared, undeclaredCreates: undeclaredCreates)
        defer { Task { await storage.close() } }
        for shape in shapes {
            await assertUndecodableRowIDMintsKey(
                storage, table: "rk_undec_decl_\(shape.label)", rowID: shape.value, path: path)
            if supportsUndeclaredTables {
                await assertUndecodableRowIDMintsKey(
                    storage, table: "rk_undec_undecl_\(shape.label)", rowID: shape.value, path: path)
            }
        }
    }

    /// V6, the insert side. A table with no key column and no `row_id` column mints a key on
    /// insert, as S-45 requires. The insert change carries that key, and the RowHandle returns
    /// the same key. The update and delete side is pinned by `noKeyColumnUpdateAndDeleteFixtures`.
    public func noKeyNoRowIdKeepsS45Rule(path: RowKeyFixturePath = .pooled) async throws {
        let declaredName = "rk_norid_decl"
        let undeclaredName = "rk_norid_undecl"
        let undeclaredCreates: [String] = supportsUndeclaredTables ? [
            #"CREATE TABLE "rk_norid_undecl" ("name" TEXT NOT NULL, "v" TEXT NOT NULL)"#,
        ] : []
        let storage = try await openRowKeyStorage(
            declared: [TableDeclaration(name: declaredName, columns: [.text("name"), .text("v")], primaryKey: [])],
            undeclaredCreates: undeclaredCreates)
        defer { Task { await storage.close() } }
        await assertMintedInsertKey(storage, table: declaredName, path: path)
        if supportsUndeclaredTables {
            await assertMintedInsertKey(storage, table: undeclaredName, path: path)
        } else {
            await assertUndeclaredInsertRefused(storage, table: undeclaredName, rowID: nil, path: path)
        }
    }
}
