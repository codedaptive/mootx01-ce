// AnomalyFlagSweepTests+AnomalousFilter.swift
// The recall admission gate uses the flags produced by the real sweep.

import Foundation
import LocusKit
import Testing
@testable import GeniusLocusKit

extension AnomalyFlagSweepTests {
    /// Compare each admission mode with an unfiltered recall of the swept estate.
    @Test("anomalousFilter partitions the baseline and nil passes hits through", arguments: [
        Optional(true), Optional(false), Optional<Bool>.none,
    ])
    func anomalousFilterAdmitsSweepResults(filter: Bool?) async throws {
        let (kit, handle) = try await openEstate()
        var ids: [String] = []
        for content in Self.cohortContents + [Self.outlierContent] {
            let drawer = try await captureInRoom(content: content, kit: kit, handle: handle)
            ids.append(drawer.id)
        }
        let changed = try await kit.anomalyFlagSweep(
            handle: handle, now: Date(timeIntervalSince1970: 1_750_000_000))
        try #require(changed == 1)

        let frame = RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .structured,
                                limit: 50, ordering: .byEventTimeDesc)
        let baseline = try await kit.recall(handle, GLKRecallRequest(
            frame: frame, mode: .locusOnly, scoring: .raw, limit: 50,
            fallback: .failClosed, origin: .internal), now: Date(timeIntervalSince1970: 1_750_000_000))
        let baselineIDs = baseline.hits.map(\.id)
        try #require(Set(ids).isSubset(of: Set(baselineIDs)))

        let result = try await kit.recall(handle, GLKRecallRequest(
            frame: frame, mode: .locusOnly, scoring: .raw, limit: 50,
            fallback: .failClosed, origin: .internal, anomalousFilter: filter), now: Date(timeIntervalSince1970: 1_750_000_000))
        let flaggedIDs = Set([ids[5]])
        switch filter {
        case .some(true):
            #expect(result.hits.map(\.id) == [ids[5]])
        case .some(false):
            #expect(result.hits.map(\.id) == baselineIDs.filter { !flaggedIDs.contains($0) })
        case .none:
            // The non-Equatable request carries the filter parameter itself.
            #expect(result.plan.effectiveMode == baseline.plan.effectiveMode)
            #expect(result.plan.frontierK == baseline.plan.frontierK)
            let weights: [KeyPath<RecallWeights, Float>] = [
                \.locus, \.bm25, \.vector, \.span, \.cross, \.matrix, \.fieldFit, \.diversity, \.graph,
            ]
            #expect(weights.map { result.plan.weights[keyPath: $0].bitPattern }
                == weights.map { baseline.plan.weights[keyPath: $0].bitPattern })
            // A locus-only recall has no union profile to compare field by field.
            #expect(result.unionProfile == nil && baseline.unionProfile == nil)
            #expect(result.withheldBySensitivity == baseline.withheldBySensitivity)
            #expect(result.denseLaneStatus == baseline.denseLaneStatus)
            #expect(result.degradedStages == baseline.degradedStages)
            #expect(result.laneRanks == baseline.laneRanks)
            #expect(result.queryLatticeAnchor == baseline.queryLatticeAnchor)
            #expect(result.crossEncoder == baseline.crossEncoder)
            #expect(result.route == baseline.route)
            #expect(result.hits.map(\.id) == baselineIDs)
            let scoreColumns: [KeyPath<RecallScoreVector, Float>] = [
                \.locus, \.bm25, \.vector, \.fieldFit, \.coOccurrence, \.temporal,
                \.graph, \.preference, \.redundancyPenalty, \.final, \.dense, \.span, \.cross,
            ]
            for (hit, original) in zip(result.hits, baseline.hits) {
                #expect(hit.drawer == original.drawer)
                #expect(hit.sources == original.sources)
                #expect(hit.explanation == original.explanation)
                #expect(hit.spanHit == original.spanHit)
                #expect(hit.score.hammingDistance == original.score.hammingDistance)
                // Compare float bits so unscored NaN columns compare byte-for-byte too.
                #expect(scoreColumns.map { hit.score[keyPath: $0].bitPattern }
                    == scoreColumns.map { original.score[keyPath: $0].bitPattern })
            }
        }
    }
}
