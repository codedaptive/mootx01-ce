// ResidentAdmissionCapTests+ClockedCases.swift
//
// ResidentAdmissionCapTests: the two inserts and the two cases that read `testNow` directly (behaviour
// d at the admission boundary, and h). They share this file because `testNow` stays file-private:
// SchemaLedgerPreparationTests declares a file-private `testNow` of its own. The suite:
// ResidentAdmissionCapTests.swift; its helpers: ResidentAdmissionCapTests+Fixtures.swift.

import Testing
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import Foundation
@testable import SynapseKit

private let testNow      = Date(timeIntervalSince1970: 1_700_000_000)

extension ResidentAdmissionCapTests {
    /// Insert the shared test vectors into `store`.
    func insertTestVectors(into store: VectorStore) async throws {
        for (id, v) in testVectors {
            try await store.addPayload(
                itemID: id, vectorIndex: 0,
                payload: VectorPayload(floats: v),
                modelID: modelID, modelVersion: modelVersion,
                filedAt: testNow
            )
        }
    }

    func insertLedgerCorpus(into store: VectorStore) async throws {
        for (id, v) in Self.ledgerCorpus {
            try await store.addPayload(
                itemID: id, vectorIndex: 0,
                payload: VectorPayload(floats: v),
                modelID: modelID, modelVersion: modelVersion,
                filedAt: testNow
            )
        }
    }

    // MARK: - Behaviour (d): formula validation via admission boundary

    /// Verifies the projection formula is actually live in the admission gate,
    /// not just in the formula comment of
    /// ResidentAdmissionCapTests+UnboundedAndProjection.swift. Uses 3 dim-2 float32 vectors (stride = 8):
    ///   projection = 3 × (8 + 2 000) = 6 024 bytes.
    /// A budget of 6 023 must refuse; 6 024 must admit.
    ///
    /// This is separate from the literal tests of
    /// ResidentAdmissionCapTests+UnboundedAndProjection.swift: those pin the cross-port
    /// constants; this proves the constants are wired into the real admission path.
    @Test("admission boundary is enforced at the exact projected byte count")
    func admissionBoundaryEnforcedAtExactProjection() async throws {
        // Stride for dim-2 float32: 2 floats × 4 bytes = 8 bytes.
        // Using hnswThreshold=50 000 so 3 records are below the threshold
        // and the "below-threshold" formula applies.
        let overhead       = 2_000   // mirrors VectorStore.floatIndexOverheadPerRecord
        let stride         = 2 * 4   // dim=2 float32
        let count          = 3       // one per test vector
        let exactProjection = count * (stride + overhead)  // 3 × 2 008 = 6 024

        let vectors: [(String, [Float])] = [
            ("p", [1, 0]),
            ("q", [0, 1]),
            ("r", [1, 1]),  // non-unit, but cosine handles that
        ]
        let insertVectors: (VectorStore) async throws -> Void = { store in
            for (id, v) in vectors {
                try await store.addPayload(
                    itemID: id, vectorIndex: 0,
                    payload: VectorPayload(floats: v),
                    modelID: modelID, modelVersion: modelVersion,
                    filedAt: testNow
                )
            }
        }

        // One byte below exact projection → must refuse.
        let refuseStore = try await makeStore(
            budget: .bytes(exactProjection - 1), hnswThreshold: 50_000
        )
        try await insertVectors(refuseStore)
        _ = try await refuseStore.findNearestFloat(
            probe: [1, 0], modelID: modelID, limit: 3
        )
        #expect(await refuseStore.floatIndexResident(for: modelID) == false)
        #expect(await refuseStore.floatIndexAdmissionRefusalCount >= 1)

        // Exactly at the projection → must admit.
        let admitStore = try await makeStore(
            budget: .bytes(exactProjection), hnswThreshold: 50_000
        )
        try await insertVectors(admitStore)
        _ = try await admitStore.findNearestFloat(
            probe: [1, 0], modelID: modelID, limit: 3
        )
        #expect(await admitStore.floatIndexResident(for: modelID) == true)
        #expect(await admitStore.floatIndexAdmissionRefusalCount == 0)
    }

    @Test("invalidate and rebuild cycles leave exactly one index charged")
    func invalidateRebuildCyclesDoNotLeak() async throws {
        let ledger = makeLedger(.bytes(Self.oneIndexBytes))
        let store = try await makeStore(ledger: ledger)
        try await insertLedgerCorpus(into: store)

        for _ in 0..<5 {
            _ = try await store.findNearestFloat(probe: [1, 0], modelID: modelID, limit: 3)
            #expect(await store.floatIndexResident(for: modelID) == true)
            #expect(ledger.reservedBytes == Self.oneIndexBytes)

            // A delete invalidates the model's index; its charge goes with it.
            try await store.deleteVector(itemID: "r", modelID: modelID)
            #expect(await store.floatIndexResident(for: modelID) == false)
            #expect(ledger.reservedBytes == 0)

            try await store.addPayload(
                itemID: "r", vectorIndex: 0,
                payload: VectorPayload(floats: [1, 1]),
                modelID: modelID, modelVersion: modelVersion,
                filedAt: testNow
            )
        }
        _ = try await store.findNearestFloat(probe: [1, 0], modelID: modelID, limit: 3)
        #expect(ledger.reservedBytes == Self.oneIndexBytes)
        #expect(await store.floatIndexAdmissionRefusalCount == 0)
        #expect(ledger.refusalCount == 0)
    }
}
