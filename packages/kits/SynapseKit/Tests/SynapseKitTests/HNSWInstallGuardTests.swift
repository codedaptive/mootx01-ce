// HNSWInstallGuardTests.swift
//
// SPEC B-13h install guard: a rebuild or a query-path load
// reads the `vectors` table, suspends, then installs the graph it built. A
// serving write or delete that lands between the read and the install must
// not be lost: the installed graph holds every serving row written before
// its install and no row deleted before it, and a load never replaces a
// graph installed while it was reading.
//
// The interleave is forced through the test-only seam
// `VectorStore._armHNSWInstallInterleave(at:_:)`, which runs a hook between
// the table read and the install of the next rebuild or load.
//
// Gate 5 (SPEC B-16a): a float batch into a shadow generation
// leaves the serving model's graph, float index, live count and membership
// epoch as they were.
//
// Gates 6 and 7 (SPEC B-13h): the query-path build of the exact
// float index reads the table, suspends, then installs. A delete in between
// is not served (gate 6a under cosine, 6b under L2), and a write in between
// is: the build abandons its install, charges nothing, and the query answers
// from the table scan.
//
// Gates 8 to 10 and 12 (SPEC B-13h):
// `publishShadowGeneration` retries a rebuild the install guard abandoned,
// three attempts in all. A counting probe re-arms the seam at `.rebuild` for
// every attempt and writes a serving row into the first N of them. One
// interfering attempt: the second installs a graph holding the write
// (gate 8). Two: the third and last attempt installs a graph holding both
// writes (gate 12). Every attempt interfering: the swap stops after three
// and the exact index answers (gate 9). None interfering: one attempt
// (gate 10). Gate 11: the first
// attempt's hook commits a publish flip of another model, which abandons that
// attempt through the flip epoch alone; the second attempt, reading the epoch
// afresh, installs.
//
// Gate 13 (SPEC B-13h): the same flip-epoch guard on the query-path load. A
// cosine query loads the persisted graph; the load's hook commits a publish
// flip of another model between the table read and the install, so the load
// installs nothing and the exact index answers with the exact top hits. The
// other half of that guard, a flip still open at the install, lives in
// ShadowSwapTests+FlipAndReclaimOverlap.swift (loadRefusesInstallWhilePublishFlipOpen), because
// holding a real flip open across a query needs ShadowSwapTests' fault storage.
//
// Rust twin: rust/src/vector_store/hnsw_install_guard_tests.rs (same gates,
// same corpus shape).
//
// Gates 1 to 5 and 8 to 13 seed 20 float rows of dimension 8 with
// hnswThreshold 10, so the cosine query path routes through the HNSW graph
// when one is resident. Gates 6 and 7 seed the
// same rows under hnswThreshold 1000, so every query takes the exact index.
// Gates 3 and 6 assert on plain findNearestFloat (no acceptingItemID), so no
// caller filter can mask a deleted row an index still serves.

import Testing
import Foundation
import Synchronization
import PersistenceKit
import PersistenceKitSQLite
@testable import SynapseKit

// MARK: - Suite

@Suite("HNSW install guard: no write or delete lost across a rebuild or load (B-13h)", .scratchDirectory)
struct HNSWInstallGuardTests {
    /// A direct publish of A preserves B's exact lane and membership stamp.
    @Test func directPublishOfOneModelLeavesAnotherModelsFloatLane() async throws {
        let storage = try await openStorage()
        let store = VectorStore(storage: storage, hnswThreshold: Self.exactThreshold)
        try await buildLanes([Self.laneB], in: store)
        try await stageLanes([Self.laneA], in: store)
        let before = await store._hnswMembershipStamp(for: Self.laneB)

        try await store.publishShadowGeneration(modelIDs: [Self.laneA])

        #expect(await store.floatIndexResident(for: Self.laneB), "direct publish must keep B's float lane")
        #expect(await store._hnswMembershipStamp(for: Self.laneB) == before,
                "direct publish must keep B's membership stamp")
        await storage.close()
    }

    /// A participant publish of A preserves B's exact lane and membership stamp.
    @Test func participantPublishOfOneModelLeavesAnotherModelsFloatLane() async throws {
        let storage = try await openStorage()
        let store = VectorStore(storage: storage, hnswThreshold: Self.exactThreshold)
        try await buildLanes([Self.laneB], in: store)
        try await stageLanes([Self.laneA], in: store)
        try await store.publishResidentIndex()
        let before = await store._hnswMembershipStamp(for: Self.laneB)

        try await store.withShadowMutationTransaction { rows in
            try await store.publishShadowRegistry(modelIDs: [Self.laneA], into: rows)
        }
        try await store.publishResidentIndex()

        #expect(await store.floatIndexResident(for: Self.laneB), "participant publish must keep B's float lane")
        #expect(await store._hnswMembershipStamp(for: Self.laneB) == before,
                "participant publish must keep B's membership stamp")
        await storage.close()
    }
}
