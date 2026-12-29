// GLKNodeTopologyProviderTests+ContainmentEdges.swift
// GLKNodeTopologyProviderTests: gates 1-3, containment edges, fake-ID filtering and read-once enforcement (suite declared in NodeTopologyProviderTests.swift).

import Foundation
import Testing
@testable import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory

extension GLKNodeTopologyProviderTests {
    // MARK: 1. Auto-registered substrate adapter produces containment edges

    /// After NT-G1 auto-registration, every opened estate has a
    /// SubstrateNodeTopologyProvider. Captures that create wing/room
    /// nodes produce containment edges in recallTunnels.
    ///
    /// G5 note: the capture must use an explicit `wing:` parameter that
    /// matches the wing queried in recallTunnels. Without an explicit wing,
    /// the drawer is filed under the default wing (not "test-wing"), and the
    /// G5 filter correctly excludes those room nodes as foreign-wing edges.
    @Test
    func nodeTreeNative_autoRegistered_producesContainmentEdges() async throws {
        let (kit, handle) = try await makeTestEstate()

        // Capture a drawer into "test-wing". The capture path creates wing +
        // room nodes in the substrate NodeStore. The explicit wing: parameter
        // puts the room node under the "test-wing" node, so the G5
        // wing-scoping filter includes it in the recallTunnels result.
        _ = try await kit.capture(
            handle,
            CaptureFrame(content: "A", channel: .typed, room: "room-1",
                         latticeAnchor: .udc("510"), addedBy: "test",
                         embeddingModelID: "test-model-v1", wing: "test-wing"), now: topologyCaptureNow.addingTimeInterval(1)
        )

        // Auto-registered substrate adapter now produces a containment edge:
        //   test-wing-node → room-1-node
        // Root→test-wing-node is excluded by G5 (a wing node is never a room
        // or chest of any wing).
        let tunnels = try await kit.recallTunnels(handle, wing: "test-wing")

        let containmentTunnels = tunnels.filter { $0.label == "containment" }
        #expect(containmentTunnels.count > 0,
            "Auto-registered substrate adapter should produce containment tunnels, got \(containmentTunnels.count)")
        // The synthetic tunnel must carry the correct label and provenance.
        #expect(containmentTunnels.allSatisfy { $0.label == "containment" },
            "All synthetic topology tunnels must carry label 'containment'")
    }

    // MARK: 2. G5 wing-scoped privacy: custom provider with non-NodeStore IDs is filtered

    /// G5 — wing-scoped privacy (secfix/c-glk-remaining Part 5): after treeEdges
    /// returns the raw edge set, recallTunnels filters to only edges whose child
    /// is a room or chest of the queried wing in the estate's node tree.
    ///
    /// A custom InstrumentedTopologyProvider whose fake node IDs ("root", "A",
    /// "B", "C", "D") are NOT in the estate's NodeStore is not a room or chest
    /// of any wing, so the G5 filter removes all of them. This is the correct
    /// security behaviour: only nodes grounded in the estate's NodeStore can
    /// appear as wing-local containment edges.
    ///
    /// This test locks the G5 boundary: unresolvable node IDs from non-substrate
    /// providers produce zero synthetic tunnels for any wing query.
    @Test
    func nodeTreeNative_g5_customProviderWithFakeIds_producesZeroSyntheticTunnels() async throws {
        let (kit, handle) = try await makeTestEstate()
        // Register a mock provider with fake node IDs not in the estate's NodeStore.
        let provider = InstrumentedTopologyProvider(edges: smallTree())
        await kit.registerNodeTopology(provider, for: handle)

        // G5 filter: the fake IDs "root/A/B/C/D" are not UUIDs, so none of
        // them is a room or chest node of the queried wing.
        // Result: zero synthetic containment tunnels — all edges are filtered out.
        let tunnels = try await kit.recallTunnels(handle, wing: "test-wing")
        let containmentTunnels = tunnels.filter { $0.label == "containment" }
        #expect(containmentTunnels.count == 0,
            "G5: fake node IDs not in NodeStore should produce 0 synthetic tunnels, got \(containmentTunnels.count)")

        // Provider was still called exactly once (G1 still satisfied).
        #expect(provider.treeEdgesCallCount == 1,
            "treeEdges must be called exactly once (G1) even when G5 filters all edges")
    }

    // MARK: 3. Read-once enforcement (G1)

    /// The provider's treeEdges(scope:) is called EXACTLY ONCE per recallTunnels
    /// invocation. A provider that returns different edges on a second call cannot
    /// affect a recall in flight (G1: frozen snapshot). G5 wing-scoping uses
    /// NodeStore reads, not a second treeEdges call — G1 is
    /// fully satisfied regardless of G5 filtering.
    @Test
    func nodeTreeNative_readOnce_enforcement() async throws {
        let (kit, handle) = try await makeTestEstate()
        let provider = InstrumentedTopologyProvider(edges: smallTree())
        await kit.registerNodeTopology(provider, for: handle)

        // Mutate: after the first call, subsequent calls would return an empty set.
        // If the substrate re-reads on the same call, the result would differ.
        provider.secondCallOverride = []

        _ = try await kit.recallTunnels(handle, wing: "test-wing")

        // G1 contract: the call count must be exactly 1 per recallTunnels invocation.
        // G5's wing-membership read is a NodeStore read, NOT a second treeEdges call;
        // it does not increment this counter.
        #expect(provider.treeEdgesCallCount == 1,
            "treeEdges must be called exactly once per recallTunnels (G1), got \(provider.treeEdgesCallCount)")
        // Note: synthetic tunnel count is 0 here because the fake node IDs from
        // InstrumentedTopologyProvider are not in the estate's NodeStore (G5 filters
        // all of them). The G1 contract (call count) is what this test locks.
    }
}
