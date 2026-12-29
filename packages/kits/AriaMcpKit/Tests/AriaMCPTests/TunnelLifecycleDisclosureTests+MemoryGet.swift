// TunnelLifecycleDisclosureTests+MemoryGet.swift: moot_memory_get depth:full lists only active tunnels.

import Testing
import Foundation
import GeniusLocusKit
@testable import LocusKit // @testable: accesses internal Estate.addTunnel
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
@testable import AriaMCP

extension TunnelLifecycleDisclosureTests {

    // MARK: - memory_get tunnel-lifecycle gate
    //
    // moot_memory_get depth:full loads tunnel rows in
    // `AriaV2GeniusLocusMemoryBackend.loadTunnels(for:ceiling:)`, which reads
    // `kit.activeTunnels(in:from:)` and `kit.activeTunnels(in:to:)`. Those reads
    // exclude tombstoned, non-active and retired tunnels in SQL.
    // tunnels array in structuredContent.data.memories[0] must be empty
    // when only non-active-lifecycle tunnels are present.
    //
    // Far endpoints are REAL drawers captured at normal sensitivity (below the
    // default elevated ceiling). This is load-bearing: a bare UUID that is not
    // in the estate is dropped by the far-endpoint visibility check in
    // loadTunnels regardless of lifecycle, so a bare-UUID test passes even when
    // the lifecycle filter is deleted. A real normal-sensitivity far endpoint
    // means the visibility check passes, and the only gate that can exclude the
    // tunnel is the lifecycle filter — which is what these tests cover.
    //
    // Positive control: an active tunnel to the same real far endpoint DOES appear
    // (proves the insert path reaches the code under test).

    /// Positive control: an active tunnel to a real far endpoint appears in depth:full.
    @Test("memory_get includes active tunnel to real far endpoint (FIND4, positive control)")
    func memoryGetIncludesActiveTunnel() async throws {
        let harness = try await makeHarness()
        let drawer = try await captureDrawer(in: harness)
        let farEndpoint = try await captureDrawer(content: "far-endpoint-active", room: "find4/far", in: harness)
        try await harness.estate.addTunnel(
            tunnelWith(sourceDrawerId: drawer.id, targetDrawerId: farEndpoint.id, lifecycle: .active)
        )

        let firstMemory = await dispatchAndGetFirstMemory(dispatcher: harness.dispatcher, memoryID: drawer.id)
        let tunnels = firstMemory?["tunnels"]?.arrayValue
        #expect(
            tunnels?.isEmpty == false,
            "active tunnel to a real far endpoint must appear in memory_get tunnels; got: \(String(describing: tunnels))"
        )
        let farID = tunnels?.first?.objectValue?["far_endpoint_id"]?.stringValue
        #expect(
            farID?.lowercased() == farEndpoint.id.lowercased(),
            "tunnel far_endpoint_id must reference the real far endpoint; got: \(String(describing: farID))"
        )
    }

    @Test("memory_get excludes proposed tunnels from depth:full tunnel rows (FIND4, v2 structural)")
    func memoryGetExcludesProposedTunnels() async throws {
        let harness = try await makeHarness()
        let drawer = try await captureDrawer(in: harness)
        // Real far endpoint at normal sensitivity — visibility check passes so
        // only the lifecycle filter can drop the tunnel.
        let farEndpoint = try await captureDrawer(content: "far-endpoint-proposed", room: "find4/far", in: harness)
        try await harness.estate.addTunnel(
            tunnelWith(sourceDrawerId: drawer.id, targetDrawerId: farEndpoint.id, lifecycle: .proposed)
        )

        let firstMemory = await dispatchAndGetFirstMemory(dispatcher: harness.dispatcher, memoryID: drawer.id)
        let tunnels = firstMemory?["tunnels"]?.arrayValue
        #expect(
            tunnels?.isEmpty == true,
            "proposed tunnel must not appear in memory_get tunnels; got: \(String(describing: tunnels))"
        )
    }

    @Test("memory_get excludes withdrawn tunnels from depth:full tunnel rows (FIND4, v2 structural)")
    func memoryGetExcludesWithdrawnTunnels() async throws {
        let harness = try await makeHarness()
        let drawer = try await captureDrawer(in: harness)
        // Real far endpoint at normal sensitivity — visibility check passes so
        // only the lifecycle filter can drop the tunnel.
        let farEndpoint = try await captureDrawer(content: "far-endpoint-withdrawn", room: "find4/far", in: harness)
        try await harness.estate.addTunnel(
            tunnelWith(sourceDrawerId: drawer.id, targetDrawerId: farEndpoint.id, lifecycle: .withdrawn)
        )

        let firstMemory = await dispatchAndGetFirstMemory(dispatcher: harness.dispatcher, memoryID: drawer.id)
        let tunnels = firstMemory?["tunnels"]?.arrayValue
        #expect(
            tunnels?.isEmpty == true,
            "withdrawn tunnel must not appear in memory_get tunnels; got: \(String(describing: tunnels))"
        )
    }

    @Test("memory_get excludes superseded tunnels from depth:full tunnel rows (FIND4, v2 structural)")
    func memoryGetExcludesSupersededTunnels() async throws {
        let harness = try await makeHarness()
        let drawer = try await captureDrawer(in: harness)
        // Real far endpoint at normal sensitivity — visibility check passes so
        // only the lifecycle filter can drop the tunnel.
        let farEndpoint = try await captureDrawer(content: "far-endpoint-superseded", room: "find4/far", in: harness)
        try await harness.estate.addTunnel(
            tunnelWith(sourceDrawerId: drawer.id, targetDrawerId: farEndpoint.id, lifecycle: .superseded)
        )

        let firstMemory = await dispatchAndGetFirstMemory(dispatcher: harness.dispatcher, memoryID: drawer.id)
        let tunnels = firstMemory?["tunnels"]?.arrayValue
        #expect(
            tunnels?.isEmpty == true,
            "superseded tunnel must not appear in memory_get tunnels; got: \(String(describing: tunnels))"
        )
    }

    /// Dispatch moot_memory_get and return the first memory's structured fields,
    /// or nil when the response carries no admissible record.
    ///
    /// Path: result["structuredContent"]["data"]["memories"][0].
    private func dispatchAndGetFirstMemory(
        dispatcher: ARIA_MCPDispatcher,
        memoryID: String
    ) async -> [String: JSONValue]? {
        let request = JSONRPCRequest(
            id: .integer(0),
            method: "tools/call",
            params: .object([
                "name": .string("moot_memory_get"),
                "arguments": .object(["memory_id": .string(memoryID)]),
            ])
        )
        let rawResponse = await dispatcher.handle(request)
        guard let response = rawResponse,
              case .result(let result) = response.payload,
              let obj = result.objectValue else { return nil }
        return obj["structuredContent"]?.objectValue?["data"]?.objectValue?["memories"]?.arrayValue?.first?.objectValue
    }
}
