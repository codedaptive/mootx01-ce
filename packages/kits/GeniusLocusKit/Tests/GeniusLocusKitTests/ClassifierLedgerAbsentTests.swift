// ClassifierLedgerAbsentTests.swift
// EstateDatabaseClassifier cases for a database with no ledger (R-1).

import Foundation
import Testing
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SQLite3
@testable import GeniusLocusKit

@Suite("Classifier ledger absent (R-1)")
struct ClassifierLedgerAbsentTests {
    @Test("an existing SQLite database without tables or a ledger is not an estate")
    func classifyExistingSQLiteRefusesADatabaseWithNoLedgerEvenWithNoTables() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        #expect(try await EstateDatabaseClassifier.classifyExistingSQLite(storage: storage) == .notAnEstate)
    }

    @Test("a dataset table without a ledger is not an estate")
    func classifyRefusesAnInMemoryDatabaseWithTablesAndNoLedgerAsNotAnEstate() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await storage.datasetStore.createDataset(
            id: UUID(), schema: DatasetSchema(columns: [.text("body")]), indexes: [])
        #expect(try await storage.schemaLedgerVersion(for: "GLKEstateFormat") == .absent)
        #expect(try await EstateDatabaseClassifier.classify(storage: storage) == .notAnEstate)
    }

    @Test("a fresh in-memory storage is new")
    func classifyMintsNewForAnEmptyDatabase() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        guard case .new = try await EstateDatabaseClassifier.classify(storage: storage) else {
            Issue.record("an empty database must classify as new")
            return
        }
        #expect(try await storage.schemaLedgerVersion(for: "GLKEstateFormat") == .absent)
    }
}
