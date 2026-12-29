import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
@testable import CognitionKit
import CognitionKitTestSupport

/// Keystones — structure lens (category 1). Reads a wing's
/// drawer-to-drawer tunnel graph and ranks the load-bearing memories by
/// surfacing NeuronKit's eigenvalue-centrality keystones. Read-only;
/// "the spine of your thinking." Swift peer of run_keystones.
@Suite("KeystonesTests")
struct KeystonesTests {

    private static let wing = "study"

    // CK-KS-1: a star graph — the hub is the load-bearing memory; topK bounds.
    @Test("star hub is the keystone")
    func starHubIsTheKeystone() async throws {
        let handle = makeTestHandle()
        let tunnels = makeTestTunnels([("hub", "s1"), ("hub", "s2"), ("hub", "s3"), ("hub", "s4")], wing: Self.wing)
        let fake = RecipeEstateReadsFake(recallTunnels: { _, wing, restricted in
            wing == Self.wing && !restricted ? tunnels : []
        })

        // now: explicit sentinel — unit tests have no real estate clock context.
        let top = try await Keystones.run(
            reads: fake, handle: handle, wing: Self.wing, topK: 3,
            now: Date(timeIntervalSince1970: 0))

        #expect(!top.isEmpty)
        #expect(top[0].id == "hub", "the hub is the load-bearing memory")
        #expect(top.count <= 3, "topK bounds the result")
    }

    // CK-KS-2: a wing with no tunnels yields an empty result — no graph.
    @Test("empty wing has no keystones")
    func emptyWingHasNoKeystones() async throws {
        let handle = makeTestHandle()
        let fake = RecipeEstateReadsFake(recallTunnels: { _, _, _ in [] })
        // now: explicit sentinel — unit tests have no real estate clock context.
        let top = try await Keystones.run(
            reads: fake, handle: handle, wing: Self.wing, topK: 5,
            now: Date(timeIntervalSince1970: 0))
        #expect(top.isEmpty)
    }
}
