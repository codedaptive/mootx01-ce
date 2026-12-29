// GLKNodeTopologyProviderTests+WingPrivacy.swift
// GLKNodeTopologyProviderTests: gates 8-9, G5 wing-scoped privacy (suite declared in NodeTopologyProviderTests.swift).

import Foundation
import Testing
@testable import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory

extension GLKNodeTopologyProviderTests {
    // MARK: 8. G5 wing-scoped privacy gate (regression lock for secfix/c-glk-remaining Part 5)

    /// The wing-scoped privacy boundary (G5) ensures that containment edges from
    /// foreign wings are never injected into a wing's tunnel read.
    ///
    /// `treeEdges(scope: nil)` returns the full estate forest; stamping every
    /// edge with the queried wing's label would leak topology across wing
    /// boundaries. Only edges whose child is a room or chest of the queried
    /// wing in the estate's node tree pass the filter.
    ///
    /// This test uses the auto-registered SubstrateNodeTopologyProvider (real
    /// NodeStore) and two distinct wings. It verifies:
    ///   - Each wing's recallTunnels returns at least one containment tunnel
    ///   - The containment tunnel sets are disjoint (no node ID shared across wings)
    ///   - A tunnel from wing-alpha never carries a targetDrawerId also found in
    ///     wing-beta's results (the privacy property)
    @Test
    func nodeTreeNative_g5_wingScoped_foreignEdgesExcluded() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "g5-privacy-test")
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: owner, now: fixedReferenceTime)

        // Capture one drawer per wing, creating distinct node trees:
        //   root → wing-alpha-node → alpha-room-node
        //   root → wing-beta-node  → beta-room-node
        _ = try await kit.capture(
            handle,
            CaptureFrame(content: "alpha content", channel: .typed, room: "alpha-room",
                         latticeAnchor: .udc("510"), addedBy: "test",
                         embeddingModelID: "test-model", wing: "wing-alpha"), now: topologyCaptureNow
        )
        _ = try await kit.capture(
            handle,
            CaptureFrame(content: "beta content", channel: .typed, room: "beta-room",
                         latticeAnchor: .udc("510"), addedBy: "test",
                         embeddingModelID: "test-model", wing: "wing-beta"), now: topologyCaptureNow.addingTimeInterval(1)
        )

        // G5: each wing's recallTunnels must return only edges belonging to that wing.
        let alphaTunnels = try await kit.recallTunnels(handle, wing: "wing-alpha")
        let betaTunnels  = try await kit.recallTunnels(handle, wing: "wing-beta")

        let alphaContainment = alphaTunnels.filter { $0.label == "containment" }
        let betaContainment  = betaTunnels.filter  { $0.label == "containment" }

        // Both wings must produce at least one containment edge
        // (proves the filter does not suppress all edges).
        #expect(alphaContainment.count >= 1,
            "wing-alpha should have at least 1 containment edge (wing→room), got \(alphaContainment.count)")
        #expect(betaContainment.count >= 1,
            "wing-beta should have at least 1 containment edge (wing→room), got \(betaContainment.count)")

        // Privacy property: the targetDrawerId sets must be disjoint.
        // Each targetDrawerId is a node UUID; wing-alpha and wing-beta have
        // separate room nodes, so intersection must be empty.
        let alphaTargetIds = Set(alphaContainment.compactMap { $0.targetDrawerId })
        let betaTargetIds  = Set(betaContainment.compactMap  { $0.targetDrawerId })
        let leaked = alphaTargetIds.intersection(betaTargetIds)
        #expect(leaked.isEmpty,
            "G5 violation: foreign-wing node IDs leaked into wing results: \(leaked)")

        // Additional integrity check: all alpha containment tunnel targetDrawerIds
        // must resolve to wing-alpha (not wing-beta or any other wing).
        let estate = try await kit.estate(for: handle)
        let alphaChildIds = Array(alphaTargetIds)
        if !alphaChildIds.isEmpty {
            let resolved = try await estate.resolveNodeNames(parentNodeIds: alphaChildIds)
            for (nodeId, pair) in resolved {
                #expect(pair.wing == "wing-alpha",
                    "G5 violation: alpha containment edge targetDrawerId \(nodeId) resolved to wing '\(pair.wing)' instead of 'wing-alpha'")
            }
        }
    }

    // MARK: 9. G5 structural exclusion: a wing named like the estate root

    /// G5 excludes root→wing edges by tree position, not by display name. The
    /// queried wing carries the estate root's display name and a second wing
    /// sits beside it; the provider supplies the whole forest with real node
    /// ids. The recall of that wing returns exactly its own wing→room edge:
    /// neither root→wing edge, so the other wing's node id never appears.
    /// Twin of the Rust `co_nt8_g5_wing_named_like_root_keeps_only_own_containment`.
    @Test
    func nodeTreeNative_g5_wingNamedLikeRoot_keepsOnlyOwnContainment() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "g5-root-name-test")
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: owner, now: fixedReferenceTime)
        let estate = try await kit.estate(for: handle)
        let nodeStore = await estate.nodeStore
        let now = Date(timeIntervalSince1970: 0)
        // createRoot returns the existing root when the estate already has one.
        let root = try await nodeStore.createRoot(displayName: "estate", now: now)
        let collidingWing = try await nodeStore.createNode(
            displayName: root.displayName, parentId: root.id, now: now)
        let ownRoom = try await nodeStore.createNode(
            displayName: "own-room", parentId: collidingWing.id, now: now)
        let otherWing = try await nodeStore.createNode(
            displayName: "other-wing", parentId: root.id, now: now)
        let otherRoom = try await nodeStore.createNode(
            displayName: "other-room", parentId: otherWing.id, now: now)
        let provider = InstrumentedTopologyProvider(edges: [
            (parent: root.id.uuidString, child: collidingWing.id.uuidString),
            (parent: root.id.uuidString, child: otherWing.id.uuidString),
            (parent: collidingWing.id.uuidString, child: ownRoom.id.uuidString),
            (parent: otherWing.id.uuidString, child: otherRoom.id.uuidString),
        ])
        await kit.registerNodeTopology(provider, for: handle)

        let tunnels = try await kit.recallTunnels(handle, wing: root.displayName)
        let edges = Set(tunnels.filter { $0.label == "containment" }.map {
            "\($0.sourceDrawerId ?? ""):\($0.targetDrawerId ?? "")"
        })
        #expect(edges == ["\(collidingWing.id.uuidString):\(ownRoom.id.uuidString)"],
            "a wing named like the root keeps only its own wing→room edge, got \(edges)")
    }
}
