// TunnelLifecycleDisclosureTests.swift: the suite and its connection_search tests. The shared harness is in
// +Support; the connection_map and memory_get tests are in +ConnectionMap and +MemoryGet.

import Testing
import Foundation
import GeniusLocusKit
@testable import LocusKit // @testable: accesses internal Estate.addTunnel
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP

/// MCP disclosure boundary enforcement for tunnel lifecycle states.
///
/// Verifies that `moot_connection_search` and `moot_connection_map` exclude
/// proposed, withdrawn, and superseded tunnels — only confirmed-active
/// (lifecycle == .active) tunnels are surfaced to AI clients.
///
/// Test strategy: create a LocusKit.Estate backed by InMemoryStorage, insert
/// tunnels with non-active lifecycle states directly into the store, then drive
/// the ARIA MCP dispatcher and assert they do NOT appear in results.
///
/// `.serialized`: each test opens live in-memory estates; preserves one-at-a-time
/// execution to prevent GeniusLocusKit actor contention.
@Suite("Tunnel lifecycle disclosure enforcement (FIND4)", .serialized)
struct TunnelLifecycleDisclosureTests {

    // MARK: - connection_search lifecycle gate
    //
    // `moot_connection_search` takes `memory_id` (UUID, required) plus `direction`
    // (outgoing|incoming|both, default both) and routes through
    // `AriaV2KnowledgeJournalService.connectionSearch` to
    // `AriaV2GeniusLocusKnowledgeJournalBackend.connectionSearch`, which reads
    // `kit.activeTunnels(in:from:)` and `kit.activeTunnels(in:to:)`. Those delegate
    // to the Estate's active-tunnel reads, which exclude tombstoned, non-active and
    // retired tunnels in SQL. Response text is "Found N authorized connections.",
    // pinned below.
    //
    // Endpoint IDs must be REAL, admissible drawers in v2, not bare UUID
    // strings: `AriaV2GeniusLocusKnowledgeJournalBackend.visibleTunnels`
    // resolves every non-nil sourceDrawerId/targetDrawerId with
    // `kit.getDrawers(in:ids:hydrationLevel:)` and drops the tunnel entirely if
    // either endpoint does not resolve to a drawer at or below the sensitivity
    // ceiling. A tunnel whose endpoints are unminted UUIDs is excluded for that
    // reason ALONE, regardless of lifecycle — which would make every "excludes"
    // assertion below pass vacuously (0 results because nothing is visible, not
    // because lifecycle filtering worked) and prove nothing. Both endpoints are
    // captured as real drawers via `captureDrawer` so the exclusion assertion
    // actually exercises the lifecycle filter behind `kit.activeTunnels`, not
    // endpoint invisibility.

    @Test("connection_search excludes proposed tunnels (FIND4, v2 memory_id/direction shape)")
    func connectionSearchExcludesProposed() async throws {
        let harness = try await makeHarness()
        let src = try await captureDrawer(content: "cs-excl-proposed-src", room: "find4/cs", in: harness)
        let tgt = try await captureDrawer(content: "cs-excl-proposed-tgt", room: "find4/cs", in: harness)
        try await harness.estate.addTunnel(
            tunnelWith(sourceDrawerId: src.id, targetDrawerId: tgt.id, lifecycle: .proposed)
        )

        let text = await dispatchAndExtractText(
            dispatcher: harness.dispatcher,
            toolName: "moot_connection_search",
            args: ["memory_id": .string(src.id), "direction": .string("outgoing")]
        )
        #expect(
            text == "Found 0 authorized connections.",
            "proposed tunnel must not appear in connection_search; got: \(text)"
        )
    }

    @Test("connection_search excludes withdrawn tunnels (FIND4, v2 memory_id/direction shape)")
    func connectionSearchExcludesWithdrawn() async throws {
        let harness = try await makeHarness()
        let src = try await captureDrawer(content: "cs-excl-withdrawn-src", room: "find4/cs", in: harness)
        let tgt = try await captureDrawer(content: "cs-excl-withdrawn-tgt", room: "find4/cs", in: harness)
        try await harness.estate.addTunnel(
            tunnelWith(sourceDrawerId: src.id, targetDrawerId: tgt.id, lifecycle: .withdrawn)
        )

        let text = await dispatchAndExtractText(
            dispatcher: harness.dispatcher,
            toolName: "moot_connection_search",
            args: ["memory_id": .string(src.id), "direction": .string("outgoing")]
        )
        #expect(
            text == "Found 0 authorized connections.",
            "withdrawn tunnel must not appear in connection_search; got: \(text)"
        )
    }

    @Test("connection_search excludes superseded tunnels (FIND4, v2 memory_id/direction shape)")
    func connectionSearchExcludesSuperseded() async throws {
        let harness = try await makeHarness()
        let src = try await captureDrawer(content: "cs-excl-superseded-src", room: "find4/cs", in: harness)
        let tgt = try await captureDrawer(content: "cs-excl-superseded-tgt", room: "find4/cs", in: harness)
        try await harness.estate.addTunnel(
            tunnelWith(sourceDrawerId: src.id, targetDrawerId: tgt.id, lifecycle: .superseded)
        )

        let text = await dispatchAndExtractText(
            dispatcher: harness.dispatcher,
            toolName: "moot_connection_search",
            args: ["memory_id": .string(src.id), "direction": .string("outgoing")]
        )
        #expect(
            text == "Found 0 authorized connections.",
            "superseded tunnel must not appear in connection_search; got: \(text)"
        )
    }

    @Test("connection_search returns active tunnels and excludes proposed on the same source (FIND4, v2 memory_id/direction shape)")
    func connectionSearchReturnsActiveExcludesProposedSameSource() async throws {
        let harness = try await makeHarness()
        let src = try await captureDrawer(content: "cs-mixed-src", room: "find4/cs", in: harness)
        let tgt1 = try await captureDrawer(content: "cs-mixed-tgt-active", room: "find4/cs", in: harness)
        let tgt2 = try await captureDrawer(content: "cs-mixed-tgt-proposed", room: "find4/cs", in: harness)

        try await harness.estate.addTunnel(
            tunnelWith(sourceDrawerId: src.id, targetDrawerId: tgt1.id, lifecycle: .active)
        )
        try await harness.estate.addTunnel(
            tunnelWith(sourceDrawerId: src.id, targetDrawerId: tgt2.id, lifecycle: .proposed)
        )

        let text = await dispatchAndExtractText(
            dispatcher: harness.dispatcher,
            toolName: "moot_connection_search",
            args: ["memory_id": .string(src.id), "direction": .string("outgoing")]
        )
        #expect(
            text == "Found 1 authorized connections.",
            "exactly one active tunnel must appear; proposed must be excluded; got: \(text)"
        )
    }
}
