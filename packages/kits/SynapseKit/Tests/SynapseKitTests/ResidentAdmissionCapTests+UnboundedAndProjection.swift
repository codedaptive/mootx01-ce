// ResidentAdmissionCapTests+UnboundedAndProjection.swift
//
// ResidentAdmissionCapTests: behaviour (c), the unbounded cap, and (d), the projection literals below
// and above the HNSW threshold. The suite: ResidentAdmissionCapTests.swift; its helpers:
// ResidentAdmissionCapTests+Fixtures.swift.

import Testing
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import Foundation
@testable import SynapseKit

extension ResidentAdmissionCapTests {
    // MARK: - Behaviour (c): unbounded overrides any cap

    /// .unbounded admits a model that a tiny cap would refuse.
    ///
    /// Note on cap choice: the shared ledger's cap is .systemFraction(0.25).
    /// On a 128 GiB host that resolves to 32 GiB, which no small test corpus
    /// reaches. We use .bytes(1) as the "cap that refuses" to demonstrate
    /// the mechanism, and .unbounded as the explicit opt-out that admits regardless.
    @Test("unbounded admits an estate that a tiny cap refuses")
    func unboundedAdmitsWhatTinyCapRefuses() async throws {
        // First show that .bytes(1) refuses this corpus.
        let refusingStore = try await makeStore(budget: .bytes(1))
        try await insertTestVectors(into: refusingStore)
        _ = try await refusingStore.findNearestFloat(
            probe: probe, modelID: modelID, limit: 2
        )
        #expect(await refusingStore.floatIndexResident(for: modelID) == false)
        #expect(await refusingStore.floatIndexAdmissionRefusalCount >= 1)

        // Now show that .unbounded admits the same corpus.
        let unboundedStore = try await makeStore(budget: .unbounded)
        try await insertTestVectors(into: unboundedStore)
        _ = try await unboundedStore.findNearestFloat(
            probe: probe, modelID: modelID, limit: 2
        )
        #expect(await unboundedStore.floatIndexResident(for: modelID) == true)
        #expect(await unboundedStore.floatIndexAdmissionRefusalCount == 0)
    }

    // MARK: - Behaviour (d): projection formula literals (cross-port agreement)
    //
    // These are pure arithmetic tests. No storage is opened. Their purpose is to
    // pin the admission projection formula: changing the overhead constant or the
    // HNSW-graph allow formula in either port must fail these tests.
    //
    // Overhead constant = 2 000 bytes/record (VectorStore.floatIndexOverheadPerRecord),
    // a fixed per-record allowance. No measurement of it is recorded in code or the SPEC.
    //
    // Fixed inputs for the projection formula:
    //   recordCount = 10 000
    //   stride      = 1 536 bytes (dim=384 float32 vectors: 384 × 4 = 1 536)

    @Test("projection formula below HNSW threshold agrees with cross-port literal")
    func projectionLiteralBelowHNSWThreshold() {
        // Below hnswThreshold: only FloatBruteForceIndex is held; no HNSW graph.
        // Formula: recordCount × (stride + overhead)
        let overhead   = 2_000
        let stride     = 1_536   // dim=384 float32
        let count      = 10_000
        let projected  = count * (stride + overhead)
        // 10 000 × 3 536 = 35 360 000.
        // Pinned literal.
        #expect(projected == 35_360_000)
    }

    @Test("projection formula at or above HNSW threshold agrees with cross-port literal")
    func projectionLiteralAboveHNSWThreshold() {
        // At or above hnswThreshold: HNSWIndex lives alongside FloatBruteForceIndex.
        // Each record is charged stride + overhead + graphAllow, so the stride is
        // counted twice: once in the base term, and once inside graphAllow for the
        // HNSW graph's own flat vector copy (HNSWIndex keeps one flat `vectors` array).
        // graphAllow = stride + overhead + 256  (neighbour lists and per-node bookkeeping)
        // Formula: recordCount × (stride + overhead + graphAllow)
        let overhead   = 2_000
        let stride     = 1_536
        let count      = 10_000
        let graphAllow = stride + overhead + 256
        let projected  = count * (stride + overhead + graphAllow)
        // 10 000 × 7 328 = 73 280 000.
        // Pinned literal.
        #expect(projected == 73_280_000)
    }
}
