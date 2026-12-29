// BatchFloatResidentCoherenceTests+Fixtures.swift
//
// The fixtures of BatchFloatResidentCoherenceTests (BatchFloatResidentCoherenceTests.swift).

import Testing
import Foundation
import Synchronization
import EngramLib
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import PersistenceKitTestSupport
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
@testable import SynapseKit

extension BatchFloatResidentCoherenceTests {
    static let now = Date(timeIntervalSince1970: 1_700_000_000)

    func makeStore() async throws -> VectorStore {
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: scratchURL("float-coherence", "sqlite3"), busyTimeout: 5.0),
            residencyHint: .ramResident))
        try await storage.open(schema: VectorStore.schemaDeclaration)
        return VectorStore(storage: storage)
    }

    func add(_ store: VectorStore, _ itemID: String, _ floats: [Float], model: String) async throws {
        try await store.addPayload(itemID: itemID, vectorIndex: 0, payload: VectorPayload(floats: floats),
                                   modelID: model, modelVersion: "1", filedAt: Self.now)
    }
}
