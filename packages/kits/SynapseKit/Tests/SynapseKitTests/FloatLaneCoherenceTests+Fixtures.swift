// FloatLaneCoherenceTests+Fixtures.swift
//
// Store, row and tie fixtures of FloatLaneCoherenceTests (FloatLaneCoherenceTests.swift).

import Testing
import PersistenceKit
import PersistenceKitSQLite
import Foundation
@testable import SynapseKit

extension FloatLaneCoherenceTests {
    private static let now = Date(timeIntervalSince1970: 1_700_000_000)

    func makeStore(_ residency: ResidencyHint = .ramResident) async throws -> VectorStore {
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: scratchURL("float-coherence", "sqlite3"), busyTimeout: 5.0),
            residencyHint: residency))
        try await storage.open(schema: VectorStore.schemaDeclaration)
        return VectorStore(storage: storage)
    }

    func add(_ store: VectorStore, _ itemID: String, _ floats: [Float],
                     model: String = "m", version: String = "1") async throws {
        try await store.addPayload(itemID: itemID, vectorIndex: 0, payload: VectorPayload(floats: floats),
                                   modelID: model, modelVersion: version, filedAt: Self.now)
    }

    /// Four rows at cosine distance exactly 1 from the probe [1, 0]: every
    /// candidate is orthogonal to it, so the order among them is the tie-break alone.
    static let tiedRows: [(String, [Float])] = [
        ("t1", [0, 1]), ("t2", [0, -1]), ("t3", [0, 2]), ("t4", [0, -3]),
    ]

    /// The engine order of `tiedRows`: content hash, then item id.
    static var tiedEngineOrder: [String] {
        tiedRows.sorted { lhs, rhs in
            let lh = fnv1a64(VectorPayload(floats: lhs.1).bytes)
            let rh = fnv1a64(VectorPayload(floats: rhs.1).bytes)
            return lh != rh ? lh < rh : lhs.0 < rhs.0
        }.map(\.0)
    }
}
