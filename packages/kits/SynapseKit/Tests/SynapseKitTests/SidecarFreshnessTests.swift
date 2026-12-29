// SidecarFreshnessTests.swift
//
// The .vec sidecar freshness check must count the SAME row set the
// sidecar is built from — serving-generation binary rows — not every binary
// row in the table.
//
// After a shadow swap publishes, the superseded generation's rows stay in the
// `vectors` table as 'pending-reclaim' until reclaimSupersededGenerations runs.
// The sidecar (rebuilt by publish) holds only the new serving rows. A freshness
// check that counts all binary rows sees 2N against a sidecar liveCount of N and
// reports the sidecar stale on every open of such an estate: a full table read,
// a resident-array rebuild, and a sidecar rewrite per process start. The count
// therefore applies the serving-generation predicate.
//
// The count alone cannot
// tell a sidecar built from the previous generation apart from the current
// one when the two generations hold the same number of rows. The sidecar
// header now carries the serving-generation stamp, and a fresh open rejects
// a sidecar whose stamp differs from the registry even at equal counts.
//
// This file declares the suite, its constants and the reopen case. The equal-count stale generation:
// +StaleGeneration; helpers: +Fixtures.

import Testing
import Foundation
import EngramLib
import PersistenceKit
@testable import SynapseKit

@Suite("SidecarFreshness", .serialized, .scratchDirectory)
struct SidecarFreshnessTests {
    static let modelID = "sidecar-freshness"

    static let filedAt = Date(timeIntervalSince1970: 1_700_000_000)

    /// Reopen after publish (superseded rows pending reclaim): the sidecar is
    /// current, so the new store loads it without a rebuild and serves exactly
    /// the serving-generation rows.
    ///
    /// Counting every binary row here would give 10 against the sidecar's
    /// liveCount of 5 and force a rebuild.
    @Test("reopen after publish with pending-reclaim rows loads the sidecar without a rebuild")
    func reopenAfterPublishDoesNotRebuildTheSidecar() async throws {
        let storage = try makeScratchStorage()
        try await storage.open(schema: VectorStore.schemaDeclaration)
        let sidecar = scratchURL("synapsekit-sidecar-freshness", "vec")

        // Store A: 5 serving rows (generation 0), then a shadow swap that
        // publishes 5 new rows. Publish rebuilds the resident array from the
        // new serving rows and rewrites the sidecar; the gen-0 rows remain
        // in the table as 'pending-reclaim'.
        let storeA = VectorStore(storage: storage, sidecarURL: sidecar)
        for i in 0..<5 { try await Self.write(storeA, itemID: "old-\(i)", engram: Self.oldEngram(UInt64(i))) }
        _ = try await storeA.beginShadowGeneration(modelIDs: [Self.modelID])
        for i in 0..<5 { try await Self.write(storeA, itemID: "new-\(i)", engram: Self.newEngram(UInt64(i))) }
        try await storeA.publishShadowGeneration(modelIDs: [Self.modelID])
        try await storeA.flush()

        // Precondition: both generations are physically present (10 binary rows).
        let allBinaryRows = try await storage.rowStore.query(
            table: "vectors",
            where: .eq(Column(table: "vectors", name: "kind"), .int(Int64(VectorKind.binary.rawValue))),
            orderBy: [], limit: nil, offset: nil)
        #expect(allBinaryRows.count == 10, "precondition: superseded rows must still be pending reclaim")

        // Store B: a fresh open over the same table and sidecar.
        let storeB = VectorStore(storage: storage, sidecarURL: sidecar)
        let hits = try await storeB.findNearest(probe: Self.newEngram(0), modelID: Self.modelID, limit: 10)
        let ids = Set(hits.map(\.itemID))
        #expect(ids == Set((0..<5).map { "new-\($0)" }),
                "reopen must serve exactly the serving-generation rows; got \(ids.sorted())")

        let rebuilds = await storeB.sidecarRebuildCount
        #expect(rebuilds == 0,
                "sidecar was current (liveCount 5 == 5 serving-generation binary rows) but was rebuilt \(rebuilds) time(s): the freshness count must apply the serving-generation predicate")
    }
}
