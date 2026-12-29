// SidecarFreshnessTests+StaleGeneration.swift
//
// SidecarFreshnessTests: an equal-count sidecar of a stale generation is rebuilt. The suite:
// SidecarFreshnessTests.swift; its helpers: SidecarFreshnessTests+Fixtures.swift.

import Testing
import Foundation
import EngramLib
import PersistenceKit
@testable import SynapseKit

extension SidecarFreshnessTests {
    /// A publish flip that committed but never rebuilt the sidecar (the
    /// process died between the two): the durable registry serves the new
    /// generation, the sidecar still holds the old one, and both hold five
    /// rows. A fresh open must rebuild from the table and serve the new rows.
    ///
    /// Without the stamp check the equal liveCount would accept the stale
    /// sidecar: no rebuild, and hits from the `old-*` ids.
    @Test("an equal-count sidecar from the previous generation is rebuilt on reopen")
    func equalCountStaleGenerationSidecarIsRebuilt() async throws {
        let storage = try makeScratchStorage()
        try await storage.open(schema: VectorStore.schemaDeclaration)
        let sidecar = scratchURL("synapsekit-sidecar-generation", "vec")

        // Store A: 5 serving rows (generation 0) flushed to the sidecar,
        // then a shadow build with 5 new rows that is NOT published
        // through the store.
        let storeA = VectorStore(storage: storage, sidecarURL: sidecar)
        for i in 0..<5 { try await Self.write(storeA, itemID: "old-\(i)", engram: Self.oldEngram(UInt64(i))) }
        try await storeA.flush()
        _ = try await storeA.beginShadowGeneration(modelIDs: [Self.modelID])
        for i in 0..<5 { try await Self.write(storeA, itemID: "new-\(i)", engram: Self.newEngram(UInt64(i))) }
        try await storeA.flush()

        // The registry flip alone, exactly the first transaction of
        // publishShadowGeneration, with the sidecar rebuild that follows
        // it never reached: serving_generation = shadow_generation, the
        // shadow cleared.
        let registry = try await storage.rowStore.query(
            table: "vector_generations", where: .isTrue, orderBy: [], limit: nil, offset: nil)
        let row = try #require(registry.first { row in
            if case let .text(m) = row["model_id"] ?? .null { return m == Self.modelID }
            return false
        })
        guard case let .int(shadow) = row["shadow_generation"] ?? .null else {
            Issue.record("precondition: the shadow generation is registered")
            return
        }
        _ = try await storage.rowStore.upsert(
            table: "vector_generations",
            values: [
                "model_id":           .text(Self.modelID),
                "serving_generation": .int(shadow),
                "shadow_generation":  .null,
                "shadow_state":       .text("pending-reclaim"),
            ],
            conflictColumns: ["model_id"])

        // Store B: a fresh open. Five sidecar rows (old generation)
        // against five serving rows (new generation): the counts agree,
        // the stamps do not.
        let storeB = VectorStore(storage: storage, sidecarURL: sidecar)
        let hits = try await storeB.findNearest(probe: Self.newEngram(0), modelID: Self.modelID, limit: 10)
        let ids = Set(hits.map(\.itemID))
        #expect(ids == Set((0..<5).map { "new-\($0)" }),
                "a reopen after an unfinished publish must serve the new generation, not the stale sidecar; got \(ids.sorted())")
        let rebuilds = await storeB.sidecarRebuildCount
        #expect(rebuilds == 1, "the stale-generation sidecar was rebuilt exactly once; got \(rebuilds)")

        // The rebuilt sidecar carries the new stamp: a third open accepts it.
        let storeC = VectorStore(storage: storage, sidecarURL: sidecar)
        _ = try await storeC.findNearest(probe: Self.newEngram(0), modelID: Self.modelID, limit: 10)
        let rebuildsC = await storeC.sidecarRebuildCount
        #expect(rebuildsC == 0, "the rebuilt sidecar is current")
    }
}
