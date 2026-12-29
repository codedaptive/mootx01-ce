// SubstrateNodeTopologyProviderTests.swift
// SubstrateNodeTopologyProvider adapter tests (NT-G1): parent, children and tree edges read from the NodeStore.

import Foundation
import Testing
@testable import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory

// MARK: - SubstrateNodeTopologyProvider adapter tests (NT-G1)

@Suite("SubstrateNodeTopologyProvider adapter (NT-G1)")
struct SubstrateNodeTopologyProviderTests {

    /// The adapter returns correct parentID for a wing node.
    @Test
    func adapter_parentID_returnsParent() async throws {
        let (kit, handle) = try await makeSubstrateTestEstate()

        // Capture a drawer to create wing + room nodes.
        _ = try await kit.capture(
            handle,
            CaptureFrame(content: "test", channel: .typed, room: "room-a",
                         latticeAnchor: .udc("510"), addedBy: "test",
                         embeddingModelID: "test-model-v1"), now: topologyCaptureNow
        )

        // The auto-registered adapter should be accessible. Get the
        // estate's storage and build a fresh adapter for direct testing.
        let nodeStore = try await getNodeStore(kit: kit, handle: handle)
        let adapter = SubstrateNodeTopologyProvider(nodeStore: nodeStore)

        // Walk the tree: root → wing → room.
        let rootEdges = await adapter.treeEdges(scope: nil)
        #expect(!rootEdges.isEmpty, "Tree should have edges after capture")

        // Verify parentID: a child's parent should match the edge parent.
        if let firstEdge = rootEdges.first {
            let parent = await adapter.parentID(of: firstEdge.child)
            #expect(parent == firstEdge.parent,
                "parentID of child should match the edge's parent")
        }
    }

    /// The adapter returns correct childIDs for the root node.
    @Test
    func adapter_childIDs_returnsChildren() async throws {
        let (kit, handle) = try await makeSubstrateTestEstate()

        _ = try await kit.capture(
            handle,
            CaptureFrame(content: "test", channel: .typed, room: "room-a",
                         latticeAnchor: .udc("510"), addedBy: "test",
                         embeddingModelID: "test-model-v1"), now: topologyCaptureNow
        )

        let nodeStore = try await getNodeStore(kit: kit, handle: handle)
        let adapter = SubstrateNodeTopologyProvider(nodeStore: nodeStore)

        // Get the root's ID from the edge set.
        let edges = await adapter.treeEdges(scope: nil)
        let rootIDs = Set(edges.map { $0.parent }).subtracting(edges.map { $0.child })
        if let rootID = rootIDs.first {
            let children = await adapter.childIDs(of: rootID)
            #expect(!children.isEmpty, "Root should have children after capture")
        }
    }

    /// treeEdges returns the full tree for scope nil.
    @Test
    func adapter_treeEdges_fullForest() async throws {
        let (kit, handle) = try await makeSubstrateTestEstate()

        // Capture into two different rooms to create multiple nodes.
        _ = try await kit.capture(
            handle,
            CaptureFrame(content: "A", channel: .typed, room: "room-a",
                         latticeAnchor: .udc("510"), addedBy: "test",
                         embeddingModelID: "test-model-v1"), now: topologyCaptureNow
        )
        _ = try await kit.capture(
            handle,
            CaptureFrame(content: "B", channel: .typed, room: "room-b",
                         latticeAnchor: .udc("510"), addedBy: "test",
                         embeddingModelID: "test-model-v1"), now: topologyCaptureNow.addingTimeInterval(1)
        )

        let nodeStore = try await getNodeStore(kit: kit, handle: handle)
        let adapter = SubstrateNodeTopologyProvider(nodeStore: nodeStore)

        let edges = await adapter.treeEdges(scope: nil)
        // root → typed-wing, typed-wing → room-a, typed-wing → room-b
        #expect(edges.count >= 3,
            "Two rooms under one wing should produce >= 3 edges, got \(edges.count)")
    }

    /// treeEdges with a scope filters to the induced subset.
    @Test
    func adapter_treeEdges_scopeFilters() async throws {
        let (kit, handle) = try await makeSubstrateTestEstate()

        _ = try await kit.capture(
            handle,
            CaptureFrame(content: "A", channel: .typed, room: "room-a",
                         latticeAnchor: .udc("510"), addedBy: "test",
                         embeddingModelID: "test-model-v1"), now: topologyCaptureNow
        )
        _ = try await kit.capture(
            handle,
            CaptureFrame(content: "B", channel: .typed, room: "room-b",
                         latticeAnchor: .udc("510"), addedBy: "test",
                         embeddingModelID: "test-model-v1"), now: topologyCaptureNow.addingTimeInterval(1)
        )

        let nodeStore = try await getNodeStore(kit: kit, handle: handle)
        let adapter = SubstrateNodeTopologyProvider(nodeStore: nodeStore)

        let allEdges = await adapter.treeEdges(scope: nil)
        let allIDs = Set(allEdges.flatMap { [$0.parent, $0.child] })

        // Scope to just the root and one wing — should exclude room edges.
        let rootIDs = allIDs.subtracting(Set(allEdges.map { $0.child }))
        if let rootID = rootIDs.first {
            let wingIDs = allEdges.filter { $0.parent == rootID }.map { $0.child }
            if let wingID = wingIDs.first {
                let scopedEdges = await adapter.treeEdges(scope: [rootID, wingID])
                #expect(scopedEdges.count == 1,
                    "Scope {root, wing} should produce 1 edge, got \(scopedEdges.count)")
                #expect(scopedEdges.first?.parent == rootID)
                #expect(scopedEdges.first?.child == wingID)
            }
        }
    }

    /// Invalid UUID strings are handled gracefully.
    @Test
    func adapter_invalidUUID_returnsNil() async throws {
        let (kit, handle) = try await makeSubstrateTestEstate()
        let nodeStore = try await getNodeStore(kit: kit, handle: handle)
        let adapter = SubstrateNodeTopologyProvider(nodeStore: nodeStore)

        let parent = await adapter.parentID(of: "not-a-uuid")
        #expect(parent == nil, "Invalid UUID should return nil")

        let children = await adapter.childIDs(of: "not-a-uuid")
        #expect(children.isEmpty, "Invalid UUID should return empty array")
    }
}

// MARK: - Helpers for SubstrateNodeTopologyProvider tests

/// Open a fresh in-memory estate for direct adapter testing.
private func makeSubstrateTestEstate() async throws -> (GeniusLocusKit, EstateHandle) {
    let kit = GeniusLocusKit()
    let owner = OwnerCredentials(ownerIdentifier: "test-owner")
    let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
    let storage = InMemoryStorage(configuration: config)
    _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
    let handle = try await kit.open(storage: storage, owner: owner, now: fixedReferenceTime)
    return (kit, handle)
}

/// Retrieve the estate's NodeStore for direct adapter construction
/// in tests. Reaches into GLK's internal registry via @testable.
private func getNodeStore(kit: GeniusLocusKit, handle: EstateHandle) async throws -> NodeStore {
    guard let estate = await kit.registry[handle] else {
        throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
    }
    return await estate.nodeStore
}
