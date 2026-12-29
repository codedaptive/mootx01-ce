// ContainerFingerprintStoreTests.swift
//
// Tests for the per-container OR-reduction aggregate (spec section
// 11.5) and its maintenance: incremental OR-in on capture, roll-up to
// the wing, rebuild tightening, and the backfill that Estate.open runs
// so an existing estate's aggregate covers every active row.

import Foundation
import SubstrateTypes
import Testing
@testable import LocusKit

@Suite("ContainerFingerprintStoreTests", .scratchDirectory)
struct ContainerFingerprintStoreTests {

    func makeStore() async throws -> (ContainerFingerprintStore, URL) {
        let url = TestStorage.tempURL()
        let store = try await ContainerFingerprintStore(storage: TestStorage.sqlite(url))
        return (store, url)
    }

    func drawer(id: String,
                        adj: Int64, op: Int64, prov: Int64,
                        parentNodeId: String = "test-parent") -> Drawer {
        let content = "c-" + id
        return Drawer(id: TestStorage.tid(id), content: content, parentNodeId: parentNodeId, addedBy: "t",
                      filedAt: Date(timeIntervalSince1970: 1_700_000_000),
                      embeddingModelID: "m",
                      provenance: prov,
                      adjectiveBitmap: adj,
                      operationalBitmap: op,
                      lineageID: UUID())
    }
}
