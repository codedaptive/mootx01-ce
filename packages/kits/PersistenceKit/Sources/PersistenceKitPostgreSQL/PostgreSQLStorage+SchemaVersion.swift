// PostgreSQLStorage+SchemaVersion.swift
//
// PostgreSQLStorage schema versions, kit rename and migrate.

import Foundation
import SubstrateTypes
import PersistenceKit
@preconcurrency import PostgresNIO
import Logging

extension PostgreSQLStorage {

    public func currentSchemaVersion() async throws -> Int {
        try await withPostgresRedaction(pool.secretForms) { try await backend.currentSchemaVersion() }
    }

    public func currentSchemaVersion(for kitID: String) async throws -> Int {
        try await withPostgresRedaction(pool.secretForms) { try await backend.currentSchemaVersion(for: kitID) }
    }

    public func schemaLedgerVersion(for kitID: String) async throws -> SchemaLedgerVersion {
        try await withPostgresRedaction(pool.secretForms) { try await backend.schemaLedgerVersion(for: kitID) }
    }

    public func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        try await withPostgresRedaction(pool.secretForms) {
            try validateKitID(oldKitID)
            try validateKitID(newKitID)
            return try await backend.renameSchemaKit(from: oldKitID, to: newKitID)
        }
    }

    public func migrate(to schema: SchemaDeclaration) async throws {
        try await open(schema: schema)
    }
}
