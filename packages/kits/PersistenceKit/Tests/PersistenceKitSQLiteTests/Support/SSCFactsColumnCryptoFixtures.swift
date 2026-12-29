// SSCFactsColumnCryptoFixtures.swift
// SSCFactsColumnCryptoTests setup: the drawers-shaped schema, scratch URL and storage.

import Testing
import Foundation
import CryptoKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport

extension SSCFactsColumnCryptoTests {

    // MARK: - Fixtures

    /// A drawers-shaped schema reduced to the columns these tests exercise:
    /// the three protected text columns plus keyID (mirrors
    /// EncryptionInvariantTests).
    func makeSchema() -> SchemaDeclaration {
        SchemaDeclaration(
            kitID: "SSCFactsCryptoKit",
            version: 1,
            tables: [
                TableDeclaration(
                    name: "drawers",
                    columns: [
                        .text("id"),
                        .text("content"),
                        .text("ssc_facts", nullable: true),
                        .text("subject", nullable: true),
                        .text("keyID", nullable: true)
                    ],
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
}
