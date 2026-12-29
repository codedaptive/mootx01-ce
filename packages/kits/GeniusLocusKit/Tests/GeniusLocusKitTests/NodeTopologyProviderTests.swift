// NodeTopologyProviderTests.swift
//
// §6 Acceptance gate tests for .nodeTreeNative recall mode and GLKNodeTopologyProvider.
//
// Tests:
//   1. nodeTreeNative_autoRegistered_producesContainmentEdges — auto-registered
//      SubstrateNodeTopologyProvider produces containment tunnels in recallTunnels
//      output (§6 gate: prove substrate adapter auto-wires on open).
//   2. nodeTreeNative_g5_customProviderWithFakeIds_producesZeroSyntheticTunnels — a
//      custom provider whose node IDs are not in the estate's NodeStore yields zero
//      "containment" tunnels in the recallTunnels output (G5), and is still called once.
//   3. nodeTreeNative_readOnce_enforcement — an instrumented provider that mutates its
//      edge set between calls shows that a second call cannot affect a recall in flight
//      (G1: the first call's result is frozen; the second-call mutation is never seen).
//   4. nodeTreeNative_mode_decodesCorrectly — GLKRecallMode.nodeTreeNative round-trips
//      through JSON and carries the expected rawValue string.
//   5. nodeTreeNative_recallRequest_delegatesToLocusOnly — a GLKRecallRequest with
//      mode .nodeTreeNative completes without error, the mode is preserved on the
//      result, and every hit (if any) carries .locusBitmap in its sources set.
//   6. nodeTreeNative_treeEdgesScope_inducedSubset — treeEdges(scope:) with a scope
//      that excludes some nodes returns only edges whose BOTH endpoints are in scope.
//   7. nodeTreeNative_callCount_exactlyOne_perRecall — the provider is called EXACTLY ONCE per
//      recallTunnels invocation (G1 contract).
//   8. nodeTreeNative_g5_wingScoped_foreignEdgesExcluded — each wing's recallTunnels
//      carries only its own containment edges (G5 wing-scoped privacy).
//   9. nodeTreeNative_g5_wingNamedLikeRoot_keepsOnlyOwnContainment — a wing named like the
//      estate root keeps only its own wing-to-room edge (G5).
//
// Tests 1-3 are in GLKNodeTopologyProviderTests+ContainmentEdges.swift, 4-7 in
// GLKNodeTopologyProviderTests+RecallMode.swift, and 8-9 (the wing-privacy gates) in
// GLKNodeTopologyProviderTests+WingPrivacy.swift. SubstrateNodeTopologyProviderTests.swift
// holds the adapter tests; InstrumentedTopologyProvider.swift the test-double provider.

import Foundation

let topologyCaptureNow = Date(timeIntervalSince1970: 1_709_618_828)
import Testing
@testable import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory

// MARK: - Helpers

/// Open an in-memory estate with a single captured drawer and return the
/// (kit, handle) pair ready for testing.
func makeTestEstate() async throws -> (GeniusLocusKit, EstateHandle) {
    let kit = GeniusLocusKit()
    let owner = OwnerCredentials(ownerIdentifier: "test-owner")
    let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
    // Estate is auto-provisioned by GLK.open
    let storage = InMemoryStorage(configuration: config)
    _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: topologyCaptureNow)
    let handle = try await kit.open(storage: storage, owner: owner, now: topologyCaptureNow)
    _ = try await kit.capture(
        handle,
        CaptureFrame(
            content: "topology-test content",
            channel: .typed,
            room: "test-room",
            latticeAnchor: .udc("510"),
            addedBy: "test",
            embeddingModelID: "test-model-v1"
        ), now: topologyCaptureNow
    )
    return (kit, handle)
}

/// Build a small 5-node tree: root → A, root → B, A → C, B → D.
/// Used across multiple tests for a consistent fixed topology.
func smallTree() -> [(parent: String, child: String)] {
    [
        (parent: "root", child: "A"),
        (parent: "root", child: "B"),
        (parent: "A",    child: "C"),
        (parent: "B",    child: "D"),
    ]
}

// MARK: - Tests

@Suite("nodeTreeNative acceptance gates (§6)")
struct GLKNodeTopologyProviderTests {
}
