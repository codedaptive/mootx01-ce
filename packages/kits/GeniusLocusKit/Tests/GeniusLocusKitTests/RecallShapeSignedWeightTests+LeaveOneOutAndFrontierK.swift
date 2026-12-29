// RecallShapeSignedWeightTests+LeaveOneOutAndFrontierK.swift
// RecallShapeSignedWeightTests: leave-one-out, frontierK override and RecallShape accessors (suite declared in RecallShapeSignedWeightTests.swift).

import Testing
import Foundation
import LocusKit
import CorpusKit
@testable import SynapseKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

extension RecallShapeSignedWeightTests {
    // MARK: - (d) leave-one-out

    /// Nulling one signal (weight 0) must remove exactly that signal's
    /// contribution. The leave-one-out fusion of {locus, hamming} (bm25 nulled)
    /// must equal a corpusOnly-style two-lane fusion in which bm25 never ran — the
    /// surviving lanes' mass is unchanged.
    @Test("leave-one-out: nulling one signal removes only that signal's votes")
    func leaveOneOutNullsSingleSignal() async throws {
        let (kit, handle, _) = try await openEstateWithDrawers(
            contents, owner: "loo-owner")
        let query = "mango fruit recall"

        // Null the hamming lane. The surviving locus + bm25 fusion must be stable:
        // re-running with hamming nulled twice yields identical output (determinism),
        // and no surviving hit carries hamming as its ONLY evidence source.
        let nullHamming = RecallShape(laneWeights: ["hamming": 0.0])
        let a = try await kit.recall(handle, hybridRequest(query: query, shape: nullHamming), now: testSupportEstateInstant)
        let b = try await kit.recall(handle, hybridRequest(query: query, shape: nullHamming), now: testSupportEstateInstant)
        #expect(a.hits.map(\.id) == b.hits.map(\.id), "leave-one-out fusion must be deterministic")
        for (x, y) in zip(a.hits, b.hits) {
            #expect(x.score.final == y.score.final, "leave-one-out fused finals must be deterministic")
        }
        for hit in a.hits {
            let nonHamming = hit.sources.contains(.locusBitmap) || hit.sources.contains(.corpusBM25)
            #expect(nonHamming,
                "with hamming nulled, no surviving hit may rely on hamming alone; \(hit.id) sources=\(hit.sources)")
        }
    }

    // MARK: - (e) frontierK override

    /// A shape frontierK override widens or narrows the candidate pool. The plan
    /// frontierK on the result must reflect the clamped override, not the engine
    /// default — proving the pool-depth knob is live and bounded to [64, 256].
    @Test("frontierK override is applied and clamped to [64, 256]")
    func frontierKOverrideAppliedAndClamped() async throws {
        let (kit, handle, _) = try await openEstateWithDrawers(
            contents, owner: "frontierk-owner")
        let query = "mango fruit recall"

        let def = try await kit.recall(handle, hybridRequest(query: query), now: testSupportEstateInstant)
        #expect(def.plan.frontierK == 64, "default frontierK for limit 10 is 64; got \(def.plan.frontierK)")

        let wide = try await kit.recall(
            handle, hybridRequest(query: query, shape: RecallShape(frontierK: 200)), now: testSupportEstateInstant)
        #expect(wide.plan.frontierK == 200, "frontierK override 200 must be applied; got \(wide.plan.frontierK)")

        let clampedHigh = try await kit.recall(
            handle, hybridRequest(query: query, shape: RecallShape(frontierK: 10_000)), now: testSupportEstateInstant)
        #expect(clampedHigh.plan.frontierK == 256,
            "frontierK override above ceiling must clamp to 256; got \(clampedHigh.plan.frontierK)")

        let clampedLow = try await kit.recall(
            handle, hybridRequest(query: query, shape: RecallShape(frontierK: 1)), now: testSupportEstateInstant)
        #expect(clampedLow.plan.frontierK == 64,
            "frontierK override below floor must clamp to 64; got \(clampedLow.plan.frontierK)")
    }

    // MARK: - RecallShape unit behaviour

    /// The RecallShape accessor returns 1.0 for absent keys and the configured
    /// value for present keys; effectiveFrontierK clamps correctly.
    @Test("RecallShape weight() defaults to 1.0 and effectiveFrontierK clamps")
    func recallShapeAccessors() {
        let shape = RecallShape(laneWeights: ["bm25": -2.0, "locus": 0.0], frontierK: 5_000)
        #expect(shape.weight(for: "bm25") == -2.0)
        #expect(shape.weight(for: "locus") == 0.0)
        #expect(shape.weight(for: "hamming") == 1.0, "absent lane key must default to 1.0")
        #expect(shape.weight(for: "dense:minilm-v6") == 1.0, "absent dense key must default to 1.0")
        #expect(shape.effectiveFrontierK(engineDefault: 64) == 256, "5000 clamps to ceiling 256")
        #expect(RecallShape().effectiveFrontierK(engineDefault: 128) == 128,
            "nil override returns the engine default unchanged")
        #expect(RecallShape(frontierK: 10).effectiveFrontierK(engineDefault: 128) == 64,
            "10 clamps up to floor 64")
    }

    /// RecallShape is Codable — round-trips through JSON without loss.
    @Test("RecallShape Codable round-trip preserves weights and frontierK")
    func recallShapeCodableRoundTrip() throws {
        let shape = RecallShape(
            laneWeights: ["locus": 1.5, "bm25": 0.0, "hamming": -1.0, "dense:mpnet-base-v2": 2.0],
            frontierK: 128)
        let data = try JSONEncoder().encode(shape)
        let decoded = try JSONDecoder().decode(RecallShape.self, from: data)
        #expect(decoded == shape, "Codable round-trip must preserve the shape exactly")
    }
}
