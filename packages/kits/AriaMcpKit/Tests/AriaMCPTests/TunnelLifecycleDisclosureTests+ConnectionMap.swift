// TunnelLifecycleDisclosureTests+ConnectionMap.swift: moot_connection_map surfaces only active tunnels.

import Testing
import Foundation
import GeniusLocusKit
@testable import LocusKit // @testable: accesses internal Estate.addTunnel
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP

extension TunnelLifecycleDisclosureTests {

    // MARK: - connection_map lifecycle gate
    //
    // `moot_connection_map` takes `memory_id` (UUID, required) plus `depth`/`limit`
    // and does a bounded bidirectional graph traversal from `memory_id`
    // (`AriaV2GeniusLocusKnowledgeJournalBackend.connectionMap`). With the default
    // depth (1), the first (and only) BFS iteration collects
    // `kit.activeTunnels(in:from:)` and `kit.activeTunnels(in:to:)` for `memory_id`,
    // the lifecycle-filtered reads, so
    // calling connection_map with `memory_id` set to the tunnel's TARGET endpoint
    // checks "who points at this drawer, excluding non-active lifecycles".
    // Response text is "Mapped N authorized connections." Endpoints are captured
    // as real drawers for the same reason as the connection_search block in
    // TunnelLifecycleDisclosureTests.swift:
    // `visibleTunnels` drops any tunnel whose endpoints do not resolve to
    // an admissible drawer, independent of lifecycle.

    @Test("connection_map excludes proposed tunnels (FIND4, v2 memory_id/depth shape)")
    func connectionMapExcludesProposed() async throws {
        let harness = try await makeHarness()
        let src = try await captureDrawer(content: "cm-excl-proposed-src", room: "find4/cm", in: harness)
        let tgt = try await captureDrawer(content: "cm-excl-proposed-tgt", room: "find4/cm", in: harness)
        try await harness.estate.addTunnel(
            tunnelWith(sourceDrawerId: src.id, targetDrawerId: tgt.id, lifecycle: .proposed)
        )

        let text = await dispatchAndExtractText(
            dispatcher: harness.dispatcher,
            toolName: "moot_connection_map",
            args: ["memory_id": .string(tgt.id)]
        )
        #expect(
            text == "Mapped 0 authorized connections.",
            "proposed tunnel must not appear in connection_map; got: \(text)"
        )
    }

    @Test("connection_map excludes withdrawn tunnels (FIND4, v2 memory_id/depth shape)")
    func connectionMapExcludesWithdrawn() async throws {
        let harness = try await makeHarness()
        let src = try await captureDrawer(content: "cm-excl-withdrawn-src", room: "find4/cm", in: harness)
        let tgt = try await captureDrawer(content: "cm-excl-withdrawn-tgt", room: "find4/cm", in: harness)
        try await harness.estate.addTunnel(
            tunnelWith(sourceDrawerId: src.id, targetDrawerId: tgt.id, lifecycle: .withdrawn)
        )

        let text = await dispatchAndExtractText(
            dispatcher: harness.dispatcher,
            toolName: "moot_connection_map",
            args: ["memory_id": .string(tgt.id)]
        )
        #expect(
            text == "Mapped 0 authorized connections.",
            "withdrawn tunnel must not appear in connection_map; got: \(text)"
        )
    }

    @Test("connection_map returns active tunnels and excludes proposed on the same target (FIND4, v2 memory_id/depth shape)")
    func connectionMapReturnsActiveExcludesProposedSameTarget() async throws {
        let harness = try await makeHarness()
        let tgt = try await captureDrawer(content: "cm-mixed-tgt", room: "find4/cm", in: harness)
        let src1 = try await captureDrawer(content: "cm-mixed-src-active", room: "find4/cm", in: harness)
        let src2 = try await captureDrawer(content: "cm-mixed-src-proposed", room: "find4/cm", in: harness)

        try await harness.estate.addTunnel(
            tunnelWith(sourceDrawerId: src1.id, targetDrawerId: tgt.id, lifecycle: .active)
        )
        try await harness.estate.addTunnel(
            tunnelWith(sourceDrawerId: src2.id, targetDrawerId: tgt.id, lifecycle: .proposed)
        )

        let text = await dispatchAndExtractText(
            dispatcher: harness.dispatcher,
            toolName: "moot_connection_map",
            args: ["memory_id": .string(tgt.id)]
        )
        #expect(
            text == "Mapped 1 authorized connections.",
            "exactly one active tunnel must appear; proposed must be excluded; got: \(text)"
        )
    }
}
