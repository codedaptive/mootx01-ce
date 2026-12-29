// FloatTableScanTests+Fixtures.swift
//
// Store, input and shape fixtures of FloatTableScanTests. The suite: FloatTableScanTests.swift.

import Testing
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import Foundation
@testable import SynapseKit

extension FloatTableScanTests {
    /// A store over an on-disk SQLite file with the given residency. The HNSW
    /// threshold is far above any corpus here, so no graph is involved.
    func sqliteStore(_ name: String, hint: ResidencyHint) async throws -> VectorStore {
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: scratchURL(name, "sqlite3"), busyTimeout: 5.0),
            residencyHint: hint))
        try await storage.open(schema: VectorStore.schemaDeclaration)
        return VectorStore(storage: storage, hnswThreshold: 1_000_000)
    }

    static func floatInput(
        _ itemID: String, _ vectorIndex: UInt32, _ floats: [Float], model: String = scanModel
    ) -> VectorPayloadInput {
        VectorPayloadInput(
            itemID: itemID, vectorIndex: vectorIndex,
            payload: VectorPayload(floats: floats),
            modelID: model, modelVersion: "1", filedAt: filedAt)
    }

    static func vector(_ rng: inout HNSWBuildRNG, _ dim: Int) -> [Float] {
        (0..<dim).map { _ in rng.unit() }
    }

    // MARK: - Memory and allocation shape

    /// Peak-memory fixture rows and the shape fixture's vector width. 600 rows of
    /// 1024 floats is 2.4 MiB of payload: several times the scan's page
    /// budget, so a scan that materialised the table would show it in its heap.
    static let shapeRows = 600

    static let shapeDim = 1024

    /// Fill a diskBacked store with `rows` distinct vectors of
    /// `shapeDim` floats, and return it with a probe.
    func shapeFixture(rows: Int) async throws -> (VectorStore, [Float]) {
        let store = try await sqliteStore("shape", hint: .diskBacked)
        var rng = HNSWBuildRNG(state: 0x5CA7_9E2F)
        for chunkStart in stride(from: 0, to: rows, by: 200) {
            let batch = (chunkStart..<min(chunkStart + 200, rows)).map { i in
                Self.floatInput(String(format: "item-%05d", i), 0, Self.vector(&rng, Self.shapeDim))
            }
            try await store.addPayloads(batch)
        }
        return (store, Self.vector(&rng, Self.shapeDim))
    }
}
