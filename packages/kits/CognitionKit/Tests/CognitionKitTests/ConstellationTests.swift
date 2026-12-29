import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
@testable import CognitionKit
import CognitionKitTestSupport

/// Constellation — structure lens (category 1). Reads a wing's
/// drawer-to-drawer tunnel graph and recovers its emergent communities by
/// surfacing NeuronKit's Louvain community detection. Read-only; "the
/// clusters I never named." Swift peer of run_constellation.
@Suite("ConstellationTests")
struct ConstellationTests {

    private static let wing = "study"

    // CK-CS-1: two disjoint cliques resolve into two emergent communities.
    @Test("two cliques, two communities")
    func twoCliquesTwoCommunities() async throws {
        let handle = makeTestHandle()
        // Two disjoint, fully connected three-node cliques.
        let tunnels = makeTestTunnels([("A1", "A2"), ("A2", "A3"), ("A1", "A3"), ("B1", "B2"), ("B2", "B3"), ("B1", "B3")], wing: Self.wing)
        let fake = RecipeEstateReadsFake(recallTunnels: { _, wing, restricted in
            wing == Self.wing && !restricted ? tunnels : []
        })
        let c = try await ConstellationLens.run(
            reads: fake, handle: handle, wing: Self.wing,
            now: Date(timeIntervalSince1970: 0))

        #expect(c.communities.count == 2, "two cliques ⇒ two emergent themes")
    }

    // CK-CS-2: a wing with no tunnels yields no communities.
    @Test("empty wing has no communities")
    func emptyWingHasNoCommunities() async throws {
        let handle = makeTestHandle()
        let tunnels = makeTestTunnels([], wing: Self.wing)
        let fake = RecipeEstateReadsFake(recallTunnels: { _, wing, restricted in
            wing == Self.wing && !restricted ? tunnels : []
        })
        // now: explicit sentinel — unit tests have no real estate clock context.
        let c = try await ConstellationLens.run(
            reads: fake, handle: handle, wing: Self.wing,
            now: Date(timeIntervalSince1970: 0))
        #expect(c.communities.isEmpty)
    }
}
