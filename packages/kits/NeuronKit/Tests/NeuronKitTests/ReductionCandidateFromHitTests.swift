// ReductionCandidateFromHitTests.swift
//
// Room resolution for `NeuronKit.ReductionCandidate.from(hit:coarseRank:nodeNames:)`.
// A candidate's `room` is the room's DISPLAY NAME, looked up in the node tree
// through `nodeNames` (keyed by the drawer's `parentNodeId`). It is never the raw
// node identifier. A node id the map does not hold yields an empty room, and an
// unhydrated hit (no drawer) yields an empty room and empty content.
//
// Twin of the Rust parity guard `rust/tests/reduction_candidate_from_hit_tests.rs`.
// The three vectors carry the same values in both ports.

import Foundation
import LocusKit
import Testing
@testable import NeuronKit
@testable import GeniusLocusKit

@Suite("ReductionCandidate.from(hit:) room resolution")
struct ReductionCandidateFromHitTests {

    /// The node tree the vectors resolve against: `node-1` is the room "Roadmap"
    /// in the wing "Projects". `node-2` is deliberately absent from the map.
    private let nodeNames: [String: (wing: String, room: String)] = [
        "node-1": (wing: "Projects", room: "Roadmap"),
    ]

    /// A zeroed dense signal. The room logic reads no score field, so every
    /// lane is zero.
    private func score() -> RecallScoreVector {
        RecallScoreVector(
            locus: 0, bm25: 0, vector: 0, fieldFit: 0, coOccurrence: 0,
            temporal: 0, graph: 0, preference: 0, redundancyPenalty: 0,
            final: 0, dense: 0)
    }

    /// A hit carrying a hydrated drawer filed under `parentNodeId`.
    private func hydratedHit(id: String, parentNodeId: String) -> RecallHit {
        RecallHit(
            id: id,
            drawer: LocusKit.Drawer(
                id: id,
                content: "fixture body",
                parentNodeId: parentNodeId,
                addedBy: "reduction-candidate-tests",
                filedAt: Date(timeIntervalSince1970: 1_700_000_000),
                embeddingModelID: "test-model-v1"),
            sources: [.locusBitmap],
            score: score(),
            explanation: [])
    }

    // V1: the parent node is in the map, so the room is the display name.
    // A regression that copied the raw `parentNodeId` into `room` would give
    // "node-1" here.
    @Test("V1: a parent node in the map yields the room's display name, not its node id")
    func resolvedParentYieldsDisplayName() {
        let candidate = NeuronKit.ReductionCandidate.from(
            hit: hydratedHit(id: "d1", parentNodeId: "node-1"),
            coarseRank: 0,
            nodeNames: nodeNames)
        #expect(candidate.room == "Roadmap")
        #expect(candidate.id == "d1")
        #expect(candidate.coarseRank == 0)
    }

    // V2: the parent node is absent from the map, so the room is empty. The
    // lookup must miss cleanly and must not fall back to the raw id.
    @Test("V2: a parent node absent from the map yields an empty room")
    func absentParentYieldsEmptyRoom() {
        let candidate = NeuronKit.ReductionCandidate.from(
            hit: hydratedHit(id: "d2", parentNodeId: "node-2"),
            coarseRank: 1,
            nodeNames: nodeNames)
        #expect(candidate.room == "")
        #expect(candidate.id == "d2")
        #expect(candidate.coarseRank == 1)
    }

    // V3: an unhydrated hit has no drawer, so there is no parent node to
    // resolve. Room and content are both empty.
    @Test("V3: an unhydrated hit yields an empty room and empty content")
    func unhydratedHitYieldsEmptyRoomAndContent() {
        let hit = RecallHit(
            id: "d3",
            drawer: nil,
            sources: [.locusBitmap],
            score: score(),
            explanation: [])
        let candidate = NeuronKit.ReductionCandidate.from(
            hit: hit,
            coarseRank: 2,
            nodeNames: nodeNames)
        #expect(candidate.room == "")
        #expect(candidate.content == "")
        #expect(candidate.id == "d3")
        #expect(candidate.coarseRank == 2)
    }
}
