// HLCRoundTripFixtures.swift
// HLCRoundTripTests setup: each suite's storage, and the HLC suite's schema.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport

extension SQLiteHLCRoundTripTests {

    func makeStorage() throws -> SQLiteStorage {
        let dbURL = PersistenceScratchDirectory.url("hlc.sqlite")
        return try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: dbURL, busyTimeout: 5.0)
        ))
    }

    func makeSchema() -> SchemaDeclaration {
        SchemaDeclaration(
            kitID: "HLCTest",
            version: 1,
            tables: [
                TableDeclaration(
                    name: "events",
                    columns: [
                        .uuid("id"),
                        .hlc("stamp")    // Declared .hlc so readColumn returns .hlc
                    ],
                    primaryKey: ["id"]
                )
            ]
        )
    }
}

extension SQLiteAuditHLCRoundTripTests {

    func makeStorage() throws -> SQLiteStorage {
        let dbURL = PersistenceScratchDirectory.url("audit.sqlite")
        return try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: dbURL, busyTimeout: 5.0)
        ))
    }
}

extension SQLiteAuditReasonRoundTripTests {

    func makeStorage() throws -> SQLiteStorage {
        let dbURL = PersistenceScratchDirectory.url("audit-reason.sqlite")
        return try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: dbURL, busyTimeout: 5.0)
        ))
    }
}
