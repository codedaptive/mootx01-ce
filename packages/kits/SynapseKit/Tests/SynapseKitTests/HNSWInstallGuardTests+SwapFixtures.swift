// HNSWInstallGuardTests+SwapFixtures.swift
//
// Fixtures of gates 8 to 12: the counting rebuild probe, the staged swap and the
// second model's shadow. The suite: HNSWInstallGuardTests.swift.

import Testing
import Foundation
import Synchronization
import PersistenceKit
import PersistenceKitSQLite
@testable import SynapseKit

extension HNSWInstallGuardTests {
    // MARK: - Gates 8 to 10: a swap retries an abandoned rebuild

    /// How many rebuild attempts the counting probe re-arms itself for. Above
    /// the swap's three attempts, so a swap that ran more of them counts more.
    static let probeCap = 8

    /// The vector of the serving row the probe writes on attempt `n`, distinct
    /// per attempt and absent from the seeded and swapped rows.
    func attemptVector(_ n: Int) -> [Float] {
        var rng = SplitMix64IG(state: 0x0351_2026_1024_0000 &+ UInt64(n))
        return randomVector(rng: &rng)
    }

    /// Arm a probe at the `.rebuild` site that counts every rebuild attempt in
    /// `attempts`. On each of the first `interfering` attempts it also writes
    /// one serving row of `modelID` (`written-during-attempt-<n>`, vector
    /// `vectors[n - 1]`) between the attempt's table read and its install,
    /// which bumps the model's HNSW membership, so that attempt abandons. The
    /// seam is one-shot: the probe re-arms itself for the next attempt, up to
    /// `probeCap` attempts.
    static func armRebuildProbe(
        _ store: VectorStore, _ attempts: AttemptCounter, interfering: Int, vectors: [[Float]]
    ) async {
        await store._armHNSWInstallInterleave(at: .rebuild) { s in
            let n = await attempts.next()
            if n <= interfering {
                try await s.addPayload(
                    itemID: "written-during-attempt-\(n)", vectorIndex: 0,
                    payload: VectorPayload(floats: vectors[n - 1]),
                    modelID: Self.modelID, modelVersion: "2", filedAt: Self.filedAt.addingTimeInterval(1))
            }
            if n < Self.probeCap {
                await armRebuildProbe(s, attempts, interfering: interfering, vectors: vectors)
            }
        }
    }

    /// What a probed swap left: the storage, the store, the swapped rows'
    /// vectors by item id, the rebuild attempts the swap ran, and the model's
    /// build count before it.
    struct ProbedSwap {
        let storage: any Storage
        let store: VectorStore
        let swapped: [String: [Float]]
        let attempts: Int
        let buildsBefore: Int
    }

    /// Seed the serving corpus with a resident graph and write `count` rows
    /// (`swapped-<i>`) into a new shadow generation of `modelID`, ready to
    /// publish. Returns the storage, the store, and the swapped rows' vectors
    /// by item id.
    func stageSwap() async throws -> (any Storage, VectorStore, [String: [Float]]) {
        let (storage, store, _) = try await seed()
        _ = try await store.beginShadowGeneration(modelIDs: [Self.modelID])
        var rng = SplitMix64IG(state: 0x0351_5A4B_2026_1024)
        var swapped: [String: [Float]] = [:]
        var batch: [VectorPayloadInput] = []
        for i in 0..<Self.count {
            let v = randomVector(rng: &rng)
            batch.append(Self.shadowInput("swapped-\(i)", v))
            swapped["swapped-\(i)"] = v
        }
        try await store.addPayloads(batch)
        return (storage, store, swapped)
    }

    /// Stage a swap of `modelID`, arm the counting probe with `interfering`
    /// interfering attempts, and publish the shadow.
    func swapWithProbe(interfering: Int) async throws -> ProbedSwap {
        let (storage, store, swapped) = try await stageSwap()
        let buildsBefore = await store.hnswBuildCount[Self.modelID] ?? 0
        let attempts = AttemptCounter()
        await Self.armRebuildProbe(
            store, attempts, interfering: interfering, vectors: (1...Self.probeCap).map(attemptVector))
        try await store.publishShadowGeneration(modelIDs: [Self.modelID])
        return ProbedSwap(
            storage: storage, store: store, swapped: swapped,
            attempts: await attempts.count, buildsBefore: buildsBefore)
    }

    /// The top hit of `probe` under cosine.
    func topHit(_ store: VectorStore, _ probe: [Float]) async throws -> String? {
        try await store.findNearestFloat(probe: probe, modelID: Self.modelID, limit: 5).first?.itemID
    }

    // MARK: - Gate 11: each swap attempt takes a fresh flip epoch

    /// The model gate 11 publishes from inside the swap's first rebuild attempt.
    static let otherModelID = "hnsw-install-guard-other-model"

    /// Rows gates 11 and 13 write into `otherModelID`'s shadow generation, so
    /// the flip they publish carries rows.
    private static let otherCount = 3

    /// Begin a shadow generation of `otherModelID` and write `otherCount` rows
    /// into it, so a publish of `otherModelID` commits a flip that carries
    /// rows. Returns the shadow generation the publish will make serving. The
    /// flip touches no row of `modelID`, so it leaves `modelID`'s membership
    /// stamp as it was and moves the flip epoch alone.
    func stageOtherShadow(_ store: VectorStore) async throws -> Int64? {
        let otherShadow = try await store.beginShadowGeneration(modelIDs: [Self.otherModelID])[Self.otherModelID]
        var rng = SplitMix64IG(state: 0x0351_0E90_2026_1024)
        var otherBatch: [VectorPayloadInput] = []
        for i in 0..<Self.otherCount {
            otherBatch.append(VectorPayloadInput(
                itemID: "other-\(i)", vectorIndex: 0, payload: VectorPayload(floats: randomVector(rng: &rng)),
                modelID: Self.otherModelID, modelVersion: "1", filedAt: Self.filedAt.addingTimeInterval(1)))
        }
        try await store.addPayloads(otherBatch)
        return otherShadow
    }
}
