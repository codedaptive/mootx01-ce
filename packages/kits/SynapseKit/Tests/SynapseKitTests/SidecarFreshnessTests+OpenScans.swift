// Sidecar reopen checks with undecodable rows and a tapped row store.

import Foundation
import Testing
import EngramLib
import PersistenceKit
@testable import SynapseKit

extension SidecarFreshnessTests {
    @Test func reopenWithUndecodableBinaryRowDoesNotRebuild() async throws {
        let storage = try makeScratchStorage()
        try await storage.open(schema: VectorStore.schemaDeclaration)
        let sidecar = scratchURL("sidecar-undecodable", "vec")
        try await insertRawVectorRow(into: storage.rowStore, cells: [
            "item_id": .text("invalid"),
            "model_id": .text(Self.modelID),
            "vector_index": .int(-1)
        ])

        let first = VectorStore(storage: storage, sidecarURL: sidecar)
        for i in 0..<3 {
            try await Self.write(first, itemID: "valid-\(i)", engram: Self.oldEngram(UInt64(i)))
        }
        _ = try await first.findNearest(probe: Self.oldEngram(0), modelID: Self.modelID, limit: 10)
        try await first.flush()

        // A sidecar that matches the table's decodable rows is accepted by the
        // warm check, so the reopen reads no full vectors rows (no recovery).
        let tapped = TapStorage(backing: storage)
        let reopened = VectorStore(storage: tapped, sidecarURL: sidecar)
        let hits = try await reopened.findNearest(probe: Self.oldEngram(0), modelID: Self.modelID, limit: 10)
        #expect(Set(hits.map(\.itemID)) == ["valid-0", "valid-1", "valid-2"])
        #expect(await reopened.sidecarRebuildCount == 0)
        #expect(tapped.tap.calls(.query, table: "vectors") == 0)
    }

    @Test func currentSidecarFirstReadDoesNotScanVectorAddresses() async throws {
        let storage = try makeScratchStorage()
        try await storage.open(schema: VectorStore.schemaDeclaration)
        let sidecar = scratchURL("sidecar-open-scan", "vec")
        let first = VectorStore(storage: storage, sidecarURL: sidecar)
        for i in 0..<3 {
            try await Self.write(first, itemID: "valid-\(i)", engram: Self.oldEngram(UInt64(i)))
        }
        _ = try await first.findNearest(probe: Self.oldEngram(0), modelID: Self.modelID, limit: 10)
        try await first.flush()

        let tapped = TapStorage(backing: storage)
        let reopened = VectorStore(storage: tapped, sidecarURL: sidecar)
        let hits = try await reopened.findNearest(probe: Self.oldEngram(0), modelID: Self.modelID, limit: 10)
        #expect(Set(hits.map(\.itemID)) == ["valid-0", "valid-1", "valid-2"])
        #expect(await reopened.sidecarRebuildCount == 0)
        #expect(tapped.tap.calls(.queryColumns, table: "vectors") == 0)

        try await reopened.deleteVector(itemID: "valid-1", modelID: Self.modelID)
        let after = try await reopened.findNearest(probe: Self.oldEngram(0), modelID: Self.modelID, limit: 10)
        #expect(Set(after.map(\.itemID)) == ["valid-0", "valid-2"])
    }
}
