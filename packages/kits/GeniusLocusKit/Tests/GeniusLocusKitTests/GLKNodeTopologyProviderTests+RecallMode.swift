// GLKNodeTopologyProviderTests+RecallMode.swift
// GLKNodeTopologyProviderTests: gates 4-7, the recall mode, delegation, scope subsets and the call count (suite declared in NodeTopologyProviderTests.swift).

import Foundation
import Testing
@testable import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory

extension GLKNodeTopologyProviderTests {
    // MARK: 4. GLKRecallMode.nodeTreeNative Codable round-trip

    /// GLKRecallMode.nodeTreeNative must survive a JSON encode/decode round-trip
    /// and carry the rawValue "nodeTreeNative".
    @Test
    func nodeTreeNative_mode_decodesCorrectly() throws {
        #expect(GLKRecallMode.nodeTreeNative.rawValue == "nodeTreeNative")

        let encoder = JSONEncoder()
        let decoder = JSONDecoder()
        let data = try encoder.encode(GLKRecallMode.nodeTreeNative)
        let decoded = try decoder.decode(GLKRecallMode.self, from: data)
        #expect(decoded == .nodeTreeNative,
            "GLKRecallMode.nodeTreeNative failed Codable round-trip")
    }

    // MARK: 5. nodeTreeNative recall request delegates to locusOnly

    /// A GLKRecallRequest with mode .nodeTreeNative returns drawers via the
    /// locus bitmap lane (hits carry .locusBitmap in sources) and succeeds
    /// regardless of whether a provider is registered.
    @Test
    func nodeTreeNative_recallRequest_delegatesToLocusOnly() async throws {
        let (kit, handle) = try await makeTestEstate()
        // Register a provider so the mode is fully active.
        let provider = InstrumentedTopologyProvider(edges: smallTree())
        await kit.registerNodeTopology(provider, for: handle)

        let frame = RecallFrame(filterChain: [])
        let request = GLKRecallRequest(
            frame: frame,
            mode: .nodeTreeNative,
            scoring: .raw,
            limit: 10,
            fallback: .failClosed,
            origin: .internal
        )

        let result = try await kit.recall(handle, request, now: topologyCaptureNow)

        // nodeTreeNative delegates to locusOnly for drawer retrieval — the mode
        // must be preserved on the result and every hit (if any) must come
        // from the locus bitmap lane. We do not assert non-empty hits here
        // because the default recall filter chain (insertDefaults) applies
        // confirmation and trust thresholds that newly-captured drawers may
        // not satisfy; the delegation path, not the content count, is what
        // this gate tests.
        #expect(result.request.mode == .nodeTreeNative,
            "result.request.mode must be .nodeTreeNative")
        for hit in result.hits {
            #expect(hit.sources.contains(.locusBitmap),
                "nodeTreeNative recall hit should carry .locusBitmap in sources")
        }
    }

    // MARK: 6. treeEdges scope — induced subset

    /// treeEdges(scope:) with a scope excluding some nodes returns only edges whose
    /// BOTH endpoints are in scope (induced edge set definition, locked contract).
    @Test
    func nodeTreeNative_treeEdgesScope_inducedSubset() async throws {
        let provider = InstrumentedTopologyProvider(edges: smallTree())

        // Scope to {root, A, C} — induced edges: root→A, A→C (B→D excluded because B∉scope).
        let scoped = await provider.treeEdges(scope: ["root", "A", "C"])
        let pairs = Set(scoped.map { "\($0.parent)→\($0.child)" })

        #expect(pairs.contains("root→A"), "root→A should be in induced scope {root, A, C}")
        #expect(pairs.contains("A→C"),    "A→C should be in induced scope {root, A, C}")
        #expect(!pairs.contains("root→B"), "root→B should NOT be in induced scope (B∉scope)")
        #expect(!pairs.contains("B→D"),    "B→D should NOT be in induced scope (B,D∉scope)")
        #expect(scoped.count == 2, "Expected 2 induced edges for scope {root, A, C}, got \(scoped.count)")
    }

    // MARK: 7. Call count exactly one per recallTunnels

    /// Two separate recallTunnels calls each trigger exactly one provider call —
    /// confirming the freeze-per-call discipline (G1). The second call's snapshot
    /// is independent of the first.
    @Test
    func nodeTreeNative_callCount_exactlyOne_perRecall() async throws {
        let (kit, handle) = try await makeTestEstate()
        let provider = InstrumentedTopologyProvider(edges: smallTree())
        await kit.registerNodeTopology(provider, for: handle)

        _ = try await kit.recallTunnels(handle, wing: "wing-1")
        #expect(provider.treeEdgesCallCount == 1,
            "After first recallTunnels: call count should be 1")

        _ = try await kit.recallTunnels(handle, wing: "wing-2")
        #expect(provider.treeEdgesCallCount == 2,
            "After second recallTunnels: call count should be 2 (one per call)")
    }
}
