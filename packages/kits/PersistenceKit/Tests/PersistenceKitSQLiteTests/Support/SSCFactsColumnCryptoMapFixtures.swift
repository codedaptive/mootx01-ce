// SSCFactsColumnCryptoMapFixtures.swift
// ProtectedColumnMapCoverageTests setup: the mapped tables, map-shaped schema, storage and plaintexts.

import Testing
import Foundation
import CryptoKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport

// MARK: - Protected-map coverage

/// The tables in the protected-column map, in a deterministic order, read
/// FROM the map rather than restated beside it.
///
/// This is what makes ProtectedColumnMapCoverageTests self-extending: a table added to
/// `rowCryptoProtectedColumnsByTable` is covered by every case there on the
/// next run, with no test edit. A suite that restated the map's contents
/// would keep passing when the map gained a wrong entry — the exact failure
/// mode these tests exist to catch.
let mappedTables: [String] = rowCryptoProtectedColumnsByTable.keys.sorted()

extension ProtectedColumnMapCoverageTests {

    // MARK: - Fixtures

    /// A schema shaped from the map: an id, the table's protected columns,
    /// and the `keyID` the seam stamps. Built from
    /// `rowCryptoProtectedColumns(for:)` so a new map entry gets a correct
    /// table without a fixture edit.
    func schema(for table: String) -> SchemaDeclaration {
        SchemaDeclaration(
            kitID: "ProtectedMapCoverageKit",
            version: 1,
            tables: [
                TableDeclaration(
                    name: table,
                    columns: [.text("id")]
                        + rowCryptoProtectedColumns(for: table).map { .text($0, nullable: true) }
                        + [.text("keyID", nullable: true)],
                    primaryKey: ["id"]
                )
            ]
        )
    }

    func freshDBURL() -> URL {
        PersistenceScratchDirectory.url("test.sqlite")
    }

    func makeStorage(_ encryption: EstateEncryptionConfig, at url: URL) throws -> SQLiteStorage {
        try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: url, busyTimeout: 5.0),
            encryptionConfig: encryption
        ))
    }

    /// A distinct plaintext per column, so a test that passes cannot be
    /// passing because two columns happened to hold the same bytes.
    func plaintext(for column: String) -> String { "plaintext body of \(column)" }
}
