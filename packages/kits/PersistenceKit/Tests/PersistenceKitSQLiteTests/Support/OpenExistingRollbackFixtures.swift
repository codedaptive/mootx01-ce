// OpenExistingRollbackFixtures.swift
// OpenExistingSQLiteTests setup: the two ways a layout is applied and the error that rolls a transaction back.

import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SQLCipher
import Testing

extension OpenExistingSQLiteTests {

    enum Application: Sendable, CaseIterable {
        case open, migrate

        func apply(_ schema: SchemaDeclaration, to storage: SQLiteStorage) async throws {
            switch self {
            case .open: try await storage.open(schema: schema)
            case .migrate: try await storage.migrate(to: schema)
            }
        }
    }

    struct Rollback: Error {}
}
