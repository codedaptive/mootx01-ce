import Testing
import PersistenceKit

enum CKSideSchemaNullWireSetup {

    private static let metaColumns = ["table_name", "primary_key", "sync_hlc", "schema_version", "is_deleted", "kit_id"]
    private static let metaColsColumns = ["table_name", "primary_key", "column_name", "col_hlc"]
    private static let tokenColumns = ["zone_name", "token", "updated_at"]

    static func expectSideSchemaTablesUnchanged(_ step: (any Storage) async throws -> Void) async throws {
        let storage = try await CKSideSchemaV9LegacyEstate.make()
        let metaBefore = try await CKSideSchemaMetaRows.read(storage, table: "_ck_sync_meta", columns: metaColumns)
        let colsBefore = try await CKSideSchemaMetaRows.read(storage, table: "_ck_sync_meta_cols",
                                                             columns: metaColsColumns)
        let tokenBefore = try await CKSideSchemaMetaRows.read(storage, table: "_ck_change_token",
                                                              columns: tokenColumns)
        #expect(metaBefore.count == 5)
        #expect(colsBefore.count == 1)
        #expect(tokenBefore.count == 1)

        try await step(storage)

        #expect(try await CKSideSchemaMetaRows.read(storage, table: "_ck_sync_meta", columns: metaColumns)
                == metaBefore, "every _ck_sync_meta row keeps its v9 values")
        #expect(try await CKSideSchemaMetaRows.read(storage, table: "_ck_sync_meta_cols", columns: metaColsColumns)
                == colsBefore, "the _ck_sync_meta_cols row is unchanged")
        #expect(try await CKSideSchemaMetaRows.read(storage, table: "_ck_change_token", columns: tokenColumns)
                == tokenBefore, "the _ck_change_token row is unchanged")
    }
}
