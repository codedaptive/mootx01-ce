// UndeclaredProjectionKeyIDTests.swift
// The store's own keyID addition on an encrypting estate is never refused (S-170 item 2).

import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SQLCipher
import SubstrateTypes
import Testing

/// The store's own keyID addition is never refused (S-170 item 2). The protected
/// column `subject` is named, and the store adds `keyID` to the SELECT for the
/// decrypt. The check sees only the caller's names, so the read must succeed.
///
/// `drawers` is a protected-column table (`rowCryptoProtectedColumnsByTable`:
/// `content`, `ssc_facts`, `subject`). Its declaration does not name `keyID`: the
/// encrypting write stamps it into a physical column the test adds after the open,
/// so a check that ran over the store's own additions would refuse this read.
@Suite("UndeclaredProjection store-added keyID", .persistenceScratchDirectory)
struct UndeclaredProjectionKeyIDTests {

    /// A projection of a protected column on an encrypting estate, whose declaration
    /// omits `keyID`, decrypts and returns no `keyID`. Twin of the Rust test
    /// `sqlite_projection_of_a_protected_column_is_not_refused_for_the_store_key_id`.
    @Test func sqliteProjectionOfAProtectedColumnIsNotRefusedForTheStoreKeyID() async throws {
        let url = PersistenceScratchDirectory.url("undeclared-projection-keyid.sqlite")
        let requested = ["id", "subject"]
        // Premise: the same check over the store's own addition would refuse the read.
        #expect(throws: StorageError.undeclaredColumn(table: "drawers", column: "keyID")) {
            try validateProjectedColumns(
                table: "drawers", columns: requested + ["keyID"],
                declared: Self.drawers.projectableColumnNames)
        }
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: url, busyTimeout: 5.0),
            encryptionConfig: EstateEncryptionConfig(.rowEncryption)
        ))
        try await storage.open(schema: Self.schema)
        try execRawSQL(url, #"ALTER TABLE "drawers" ADD COLUMN "keyID" TEXT"#)
        _ = try await storage.rowStore.insert(table: "drawers", values: [
            "id": .text("d1"),
            "content": .text("original body"),
            "subject": .text("a summary of the body"),
        ])
        let rows = try await storage.rowStore.query(
            table: "drawers", where: nil, orderBy: [], limit: nil, offset: nil,
            columns: requested)
        #expect(rows.count == 1)
        #expect(rows.first?["subject"] == .text("a summary of the body"),
                "the protected column decrypts through the store's own keyID")
        #expect(rows.first.map { $0.values.keys.sorted() } == requested,
                "the caller's projection carries no keyID")
        await storage.close()
    }
}
