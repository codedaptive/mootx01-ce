// RecallRoomDisplayNameTests.swift
//
// The `room` field on PreciseMatch and ConnectedMatch is the parent node's
// display name (the room label, for example "ledger"). It is resolved through
// resolveNodeNames(handle, parentNodeIds:). It is never the parent node's
// id. A parent node that cannot be resolved gives "".
//
// Topology for the ConnectedRecall walk-only tests:
//
//   ledger (anchor A, indexed) --tunnel--> hall (bridge B, NOT indexed)
//                                          --tunnel--> archive (target T, NOT indexed)
//
// A is the only drawer that matches the query, so it is the only BM25 and
// vector hit. B is one hop from A, so the graph lane proposes it as an anchor
// neighbour. T is two hops from A, so the graph lane never proposes it. The
// walk from A reaches T, which makes T a walk-only row with source "walk".
//
// One test keeps a live estate: the walk-only row of a real estate, where
// GLK's own resolveNodeNames and walk hydration name the room of a captured
// node. B and T are captured into the estate but never indexed into the
// corpus or the vector store. An indexed drawer would be a BM25 or vector
// hit, which makes it an anchor. An anchor reports source "anchor" or "both",
// so it could not exercise the walk-only path.
//
// Every other test runs the recipe on scripted GeniusLocusKit reads
// (RecipeEstateReadsFake) for an estate indexed in BM25 and vectors. Its
// parent node ids differ from the room names they resolve to, so a row that
// passed the raw id through would fail, and the orphan's node is unknown to
// the resolver. Those tests emit no telemetry and hold no lock.
//
// This file holds the suite and its shared constants. The live estate is in
// RecallRoomDisplayNameTests+Fixture.swift, the scripted estate in
// +ScriptedEstate.swift, and the tests in +ConnectedRecall.swift and +Recipes.swift.

import Testing
import Foundation

@Suite("RecallRoomDisplayName")
struct RecallRoomDisplayNameTests {

    /// Every drawer and tunnel in these tests sits in this wing.
    /// `recallTunnels(wing:)` and `ConnectedRecall.run(wing:)` both key on it.
    static let wing = "ops"

    /// Fixed reference time. Ranking must be reproducible, so the tests never
    /// call Date() for a timestamp that affects the result.
    static let seedTime = Date(timeIntervalSinceReferenceDate: 1_000_000)

    static let query = "quarterly reconciliation ledger"
    static let anchorContent = "The quarterly reconciliation ledger closed at 4217 pounds."
    static let bridgeContent = "Cross-reference note for the batch."
    static let targetContent = "Retired batch notes kept for reference."
}
