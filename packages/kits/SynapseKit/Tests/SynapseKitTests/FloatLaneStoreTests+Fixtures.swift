// FloatLaneStoreTests+Fixtures.swift
//
// The clock and store fixture of FloatLaneStoreTests (FloatLaneStoreTests.swift).

import Testing
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import Foundation
@testable import SynapseKit

extension FloatLaneStoreTests {
    static let now = Date(timeIntervalSince1970: 1_700_000_000)

    func makeStore() async throws -> VectorStore {
        let storage = try makeScratchStorage()
        try await storage.open(schema: VectorStore.schemaDeclaration)
        return VectorStore(storage: storage)
    }
}
