// SessionHybridTests.swift
//
// Conformance tests for the "session_hybrid" named RecallShape preset and
// the SessionHybridFusion post-processing engine.
//
// Tests cover:
//   Preset reachability — ShapedRecall.run() accepts "session_hybrid".
//   Temporal window boost — drawers inside the createdAfter/createdBefore
//     window rank higher than out-of-window drawers when temporal bounds
//     are present in the filter.
//   Speaker-aware boost — MCP-agent-authored drawers rank higher when the
//     query contains assistant self-reference patterns.
//   Evidence gate — a query-matching (evidence-bearing) drawer is never
//     displaced by an unrelated but temporally/speaker-boosted drawer.
//   Determinism — same inputs produce identical ranking across two calls.
//   No-boost no-op — when filter has no temporal bounds and query has no
//     self-reference, SessionHybridFusion returns hybridRecall order.
// This file holds the first two; the rest are in the SessionHybridTests+*.swift
// extensions (SpeakerBoost, EvidenceGate, CueTerms, NoBoost).
//
// ISOLATION: no test here emits telemetry, so none holds the cognition lock.
// The ShapedRecall.run() test reaches hybrid recall through the recipe's
// `hybridRecallHook` (`fakeHybridRecall`), not NeuronKit's emitting one, and
// reads room names from RecipeEstateReadsFake; the other tests exercise
// SessionHybridFusion directly (pure data-in/data-out).
// Over 150 lines: one suite's tests; the small-files rule starts a new test file past 300 lines.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
@testable import CognitionKit
import CognitionKitTestSupport

/// Fixed capture instant keeps fixture filing times deterministic.
private let sessionHybridCaptureNow = Date(timeIntervalSince1970: 1_800_000_000)

@Suite("SessionHybridTests")
struct SessionHybridTests {

    // MARK: - Preset reachability

    @Test("ShapedRecall.run() accepts session_hybrid and returns results")
    func shapedRecallAcceptsSessionHybrid() async throws {
        // One captured drawer so recall has something to return, in an
        // in-memory estate with no scoring provider: hybrid recall over it is
        // `fakeHybridRecall` with the degraded scored lane.
        let drawer = makeTestDrawer(
            content: "discussion about quantum entanglement",
            parentNodeId: "q-room-node", filedAt: sessionHybridCaptureNow)
        let reads = RecipeEstateReadsFake()
        await scriptRoomNames(reads, rooms: ["q-room-node": "q-room"], wing: "w")
        var recipe = ShapedRecall()
        recipe.hybridRecallHook = fakeHybridRecall([drawer])

        let input = ShapedRecall.Input(
            query: "quantum",
            preset: "session_hybrid",
            filter: .unconfirmed,
            limit: 10,
            now: Date(timeIntervalSince1970: 1_700_000_000))
        let output = try await recipe.run(
            input: input, estate: makeTestHandle(), reads: reads, kit: GeniusLocusKit())
        #expect(output.appliedPreset == "session_hybrid")
    }

    // MARK: - Temporal window boost

    @Test("temporal window boost: in-window drawer rises above out-of-window drawer with same content")
    func temporalWindowBoostOrderingEffect() {
        // Two drawers with nearly identical content. The only difference is
        // eventTime: one is inside the session window, one is outside.
        //
        // Without temporal boost both would have the same base score.
        // With temporal boost the in-window drawer should score higher.
        let now = Date(timeIntervalSinceReferenceDate: 1_000_000)
        let windowStart = now.addingTimeInterval(-7200)  // 2 hours ago
        let windowEnd   = now.addingTimeInterval(-600)   // 10 minutes ago

        let inWindow = Drawer(
            id: "in-window",
            content: "session content",
            parentNodeId: "room-1",
            sourceFile: nil,
            chunkIndex: nil,
            addedBy: "user",
            filedAt: now.addingTimeInterval(-3600),  // 1 hour ago — inside [2h, 10min) window
            eventTime: now.addingTimeInterval(-3600),
            embeddingModelID: "test-v1",
            tombstonedAt: nil,
            removedByBatch: nil)

        let outWindow = Drawer(
            id: "out-window",
            content: "session content",
            parentNodeId: "room-1",
            sourceFile: nil,
            chunkIndex: nil,
            addedBy: "user",
            filedAt: now.addingTimeInterval(-86400),  // 1 day ago — outside window
            eventTime: now.addingTimeInterval(-86400),
            embeddingModelID: "test-v1",
            tombstonedAt: nil,
            removedByBatch: nil)

        // hybridRecall would rank them equally (both rank 0 and 1 via RRF).
        // Place in-window at rank 1, out-of-window at rank 0 to test boost
        // can reorder near-equals.
        let drawers = [outWindow, inWindow]  // out-of-window ranked first by hybridRecall
        let filter = Filter.all([
            .createdAfter(windowStart),
            .createdBefore(windowEnd),
        ])

        let result = SessionHybridFusion.boost(
            drawers: drawers,
            filter: filter,
            query: "session topic",
            limit: 10)

        #expect(result.count == 2)
        // in-window drawer should now rank first because temporal boost lifted it.
        #expect(result[0].drawer.id == "in-window",
                "temporal boost must lift in-window drawer above out-of-window drawer")
    }

    @Test("temporal window boost is inactive when no temporal bounds in filter")
    func temporalBoostInactiveWithoutBounds() {
        // When filter has no createdAfter/createdBefore, the temporal window
        // extraction returns nil and no temporal delta is applied.
        let now = Date(timeIntervalSinceReferenceDate: 1_000_000)
        let recent = Drawer(
            id: "recent",
            content: "something",
            parentNodeId: "room-1",
            sourceFile: nil, chunkIndex: nil,
            addedBy: "user",
            filedAt: now,
            eventTime: now,
            embeddingModelID: "test-v1",
            tombstonedAt: nil, removedByBatch: nil)
        let older = Drawer(
            id: "older",
            content: "something",
            parentNodeId: "room-1",
            sourceFile: nil, chunkIndex: nil,
            addedBy: "user",
            filedAt: now.addingTimeInterval(-86400),
            eventTime: now.addingTimeInterval(-86400),
            embeddingModelID: "test-v1",
            tombstonedAt: nil, removedByBatch: nil)

        // No temporal bounds in filter — any SourceType filter, no time bounds.
        let result = SessionHybridFusion.boost(
            drawers: [older, recent],
            filter: .unconfirmed,
            query: "something",
            limit: 10)

        // With no temporal boost, hybridRecall order is preserved (older first,
        // as passed in). Neither drawer gets a boost. The stable sort keeps
        // original order for equal scores.
        #expect(result[0].drawer.id == "older",
                "no temporal boost — original hybridRecall order preserved")
    }
}
