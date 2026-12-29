// RecordingPlan.swift
//
// The estates and recipe calls GLKRecallRecorder records. Its precise-estate
// seeding, which needs SynapseKit, is in RecordingPlan+PreciseEstate.swift.

import Foundation
@testable import GeniusLocusKit
import LocusKit
import NeuronKit
@testable import CognitionKit

/// The estates and calls the recording is made from: the PreciseRecallTests
/// and DistilledRecallTests CK-DR-5 setups and calls.
enum RecordingPlan {
    static let indemnity = [
        "the war indemnity imposed by the treaty was 11 million gold marks",
        "the war indemnity imposed by the treaty was 46 million gold marks",
        "the war indemnity imposed by the treaty was 23 million gold marks",
    ]
    static let indemnityQuery = "the war indemnity was 46 million marks"
    static let revenueQuery = "Helsinki division revenue 46 million"
    static let berlinQuery = "Berlin division 42 million"
    static let diversityManifest = RecallTuningManifest(
        rrfK: 60, mmrLambda: 0.01, rrfBm25Weight: 0.3, rrfVectorWeight: 0.7)

    static func precise(_ query: String, limit: Int, pool: Int, composition: String? = nil)
        -> GLKRecallRecording.RunInputs
    {
        .init(recipe: "precise", query: query, limit: limit, pool: pool, composition: composition)
    }

    static let snapshots: [GLKRecallRecording.SnapshotInputs] = [
        .init(snapshot: "indemnity", contents: indemnity, provisionedTuning: nil, estateOf: nil, runs: [
            precise(indemnityQuery, limit: 10, pool: 30),
            precise(indemnityQuery, limit: 10, pool: 30, composition: "hamming+tokenExact"),
            precise(indemnityQuery, limit: 10, pool: 30, composition: "text+mmr"),
        ]),
        .init(snapshot: "revenue", contents: [
            "quarterly revenue for the Helsinki division was 11 million euros",
            "quarterly revenue for the Helsinki division was 46 million euros",
        ], provisionedTuning: nil, estateOf: nil,
        runs: [precise(revenueQuery, limit: 1, pool: 30)]
            + NeuronKit.CompositionGrid.names.map { precise(revenueQuery, limit: 10, pool: 30, composition: $0) }),
        .init(snapshot: "bridge", contents: [
            "the bridge over the river was 200 metres long",
            "the bridge over the river was 350 metres long",
            "the bridge over the river was 90 metres long",
        ], provisionedTuning: nil, estateOf: nil,
        runs: [precise("the bridge was 350 metres long", limit: 5, pool: 1)]),
        .init(snapshot: "berlin-default", contents: [
            "revenue report for Berlin division: 42 million euros for fiscal quarter",
            "revenue report for Berlin division: 42 million euros second quarter",
            "revenue report for Berlin division: 42 million euros third quarter",
            "berlin quarterly earnings totalled forty-two million",
        ], provisionedTuning: nil, estateOf: nil,
        runs: [precise(berlinQuery, limit: 4, pool: 30, composition: "text+mmr")]),
        .init(snapshot: "berlin-diversity", contents: [], provisionedTuning: diversityManifest,
              estateOf: "berlin-default",
              runs: [precise(berlinQuery, limit: 4, pool: 30, composition: "text+mmr")]),
        .init(snapshot: "indemnity-explicit-default", contents: indemnity, provisionedTuning: .default,
              estateOf: nil,
              runs: [precise(indemnityQuery, limit: 10, pool: 30, composition: "text+mmr")]),
        .init(snapshot: "distilled-economics", contents: [
            "The economics meeting covered the quarterly forecast and revenue targets.",
            "Infrastructure costs rose by twelve percent. The vendor adjusted rates.",
            "Team velocity metrics improved across all product areas this quarter.",
        ], provisionedTuning: nil, estateOf: nil,
        runs: [.init(recipe: "distilled", query: "economics quarterly", limit: nil, pool: nil, composition: nil)]),
    ]

    /// Capture-order anchor of the precise estates (`preciseNow`).
    static let preciseNow = Date(timeIntervalSinceReferenceDate: 1_000_000)

    /// The DistilledRecallTests estate: an in-memory estate, every body
    /// captured at the suite's `t0`, no corpus registered.
    static func seedDistilledEstate(capturing contents: [String]) async throws
        -> (GeniusLocusKit, EstateHandle, [String])
    {
        let suite = DistilledRecallTests()
        let (kit, handle) = try await suite.openEstate()
        var ids: [String] = []
        for content in contents { ids.append(try await suite.capture(content, kit: kit, handle: handle)) }
        return (kit, handle, ids)
    }

    enum InstantError: Error, Equatable {
        case unknownRecipe(String)
        case noRun(snapshot: String)
    }

    static func now(recipe: String) throws -> Date {
        switch recipe {
        case "distilled": DistilledRecallTests().t0
        case "precise": preciseNow
        default: throw InstantError.unknownRecipe(recipe)
        }
    }

    static func now(snapshot: String) throws -> Date {
        guard let recipe = snapshots.first(where: { $0.snapshot == snapshot })?.runs.first?.recipe else {
            throw InstantError.noRun(snapshot: snapshot)
        }
        return try now(recipe: recipe)
    }

    static func execute(
        _ run: GLKRecallRecording.RunInputs, reads: some RecipeEstateReads, handle: EstateHandle
    ) async throws -> RunOutput {
        let now = try now(recipe: run.recipe)
        if run.recipe == "distilled" {
            let output = try await DistilledRecall().run(
                input: DistilledRecall.Input(
                    query: run.query, referenceExpansionLimits: DistilledRecallTests().limits, now: now),
                estate: handle, reads: reads)
            return RunOutput(distilled: output.matches, discrimination: output.discrimination)
        }
        let matches = try await PreciseRecall.run(
            reads: reads, handle: handle, query: run.query, filter: .unconfirmed,
            limit: run.limit ?? 10, pool: run.pool ?? PreciseRecall.defaultPool, composition: run.composition,
            now: now)
        return RunOutput(precise: matches)
    }
}
