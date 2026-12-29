// DrawerIDLookupSharedTests+Tunnels.swift

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import SubstrateLib
import SubstrateTypes
import Testing
@testable import LocusKit

extension DrawerIDLookupSharedTests {

    // MARK: - 4. Tunnel endpoints

    /// Single-drawer tunnel reads find endpoints stored in the other spelling, keep the stored
    /// endpoint text, and return tunnels in filedAt order.
    @Test("tunnel_endpoint_reads_match_other_spelling", arguments: backends)
    func tunnel_endpoint_reads_match_other_spelling(_ backend: String) async throws {
        let h = try await lookupHarness(backend)
        let first = TestStorage.tid("endpoint-first"), second = TestStorage.tid("endpoint-second")
        _ = try await h.store.addTunnel(lookupTunnel(first, source: vectorLower, target: secondUpper, at: 10))
        _ = try await h.store.addTunnel(lookupTunnel(second, source: vectorLower, target: secondLower, at: 20))
        let from = try await h.store.activeTunnelsFrom(drawerId: vectorUpper)
        #expect(from.map(\.id) == [first, second], "\(backend): the upper source finds both lowercase-stored tunnels")
        #expect(from.first?.sourceDrawerId == vectorLower, "\(backend): the source endpoint is returned as stored")
        let to = try await h.store.activeTunnelsTo(drawerId: secondLower)
        #expect(to.map(\.id) == [first, second], "\(backend): the lower target finds the uppercase-stored tunnel too")
        #expect(to.first?.targetDrawerId == secondUpper, "\(backend): the target endpoint is returned as stored")
    }

    /// Batch tunnel reads key each group by the caller's spelling, keep each tunnel once, and
    /// order each group by filedAt.
    @Test("tunnel_batch_reads_group_by_caller_spelling", arguments: backends)
    func tunnel_batch_reads_group_by_caller_spelling(_ backend: String) async throws {
        let h = try await lookupHarness(backend)
        let first = TestStorage.tid("batch-first"), second = TestStorage.tid("batch-second")
        let third = TestStorage.tid("batch-third")
        _ = try await h.store.addTunnel(lookupTunnel(first, source: vectorLower, target: secondUpper, at: 10))
        _ = try await h.store.addTunnel(lookupTunnel(second, source: vectorLower, target: secondUpper, at: 20))
        _ = try await h.store.addTunnel(lookupTunnel(third, source: secondUpper, target: vectorUpper, at: 30))
        let grouped = try await h.store.activeTunnelsFrom(drawerIds: [vectorUpper, secondLower])
        #expect(grouped[vectorUpper]?.map(\.id) == [first, second],
                "\(backend): the group is keyed by the caller's uppercase spelling")
        #expect(grouped[secondLower]?.map(\.id) == [third],
                "\(backend): the group is keyed by the caller's lowercase spelling")
        let both = try await h.store.activeTunnelsFrom(drawerIds: [vectorUpper, vectorLower])
        #expect(both[vectorUpper]?.map(\.id) == [first, second],
                "\(backend): a tunnel read under both spellings appears once, under the caller's spelling")
    }

    /// Active-touching reads find lowercase UUID and non-UUID endpoints through uppercase
    /// caller probes (B-11b's extra non-UUID case folding).
    @Test("active_touching_keeps_case_folding", arguments: backends)
    func active_touching_keeps_case_folding(_ backend: String) async throws {
        let h = try await lookupHarness(backend)
        let uuidTunnel = TestStorage.tid("touch-uuid"), roomTunnel = TestStorage.tid("touch-room")
        _ = try await h.store.addTunnel(lookupTunnel(uuidTunnel, source: vectorLower, target: secondUpper, at: 10))
        _ = try await h.store.addTunnel(lookupTunnel(roomTunnel, source: vectorUpper, target: "room-a", at: 20))
        let touching = try await h.store.activeTunnels(kinds: [.references], touching: [vectorUpper], direction: .outgoing)
        #expect(touching.map(\.id) == [uuidTunnel, roomTunnel], "\(backend): the uppercase probe finds both sources")
        let room = try await h.store.activeTunnels(kinds: [.references], touching: ["ROOM-A"], direction: .incoming)
        #expect(room.map(\.id) == [roomTunnel], "\(backend): the non-UUID probe folds case (B-11b)")
    }

    // MARK: - 5. Outline

    /// Outline children and ancestors found by a drawer's other spelling return stored endpoints.
    @Test("outline_reads_match_other_spelling", arguments: backends)
    func outline_reads_match_other_spelling(_ backend: String) async throws {
        let h = try await lookupHarness(backend)
        _ = try await h.store.addTunnel(lookupTunnel(
            TestStorage.tid("outline-edge"), source: vectorUpper, target: secondLower, kind: .parent, orderKey: 1))
        let children = try await h.store.outlineChildren(of: secondUpper)
        #expect(children.map(\.sourceDrawerId) == [vectorUpper], "\(backend): the upper parent finds its lowercase-stored parent edge")
        let ancestors = try await h.store.outlineAncestors(of: vectorLower)
        #expect(ancestors == [secondLower], "\(backend): the lower child walks up to the stored parent")
    }

    /// Reparenting under the other spelling tombstones the existing parent edge, so the child keeps one
    /// active parent.
    @Test("reparent_keeps_one_active_parent_across_spellings", arguments: backends)
    func reparent_keeps_one_active_parent_across_spellings(_ backend: String) async throws {
        let h = try await lookupHarness(backend)
        let oldParent = TestStorage.tid("parent-old"), newParent = TestStorage.tid("parent-new")
        _ = try await h.store.addTunnel(lookupTunnel(
            TestStorage.tid("edge-old"), source: vectorUpper, target: oldParent, kind: .parent, orderKey: 1))
        try await h.store.reparentDrawer(vectorLower, newParentId: newParent, orderKey: 2,
                                         wing: "Wing", room: "Room", addedBy: "test",
                                         now: lookupEpoch.addingTimeInterval(100))
        #expect(try await h.store.outlineChildren(of: oldParent).isEmpty,
                "\(backend): the old parent edge is tombstoned")
        let parents = try await h.store.activeTunnelsFrom(drawerIds: [vectorUpper, vectorLower])
            .values.flatMap { $0 }.filter { $0.kind == .parent }
        #expect(parents.count == 1, "\(backend): the child holds one active parent edge in either spelling")
    }

    // MARK: - 6. Tunnel sensitivity

    /// A tunnel whose source is the other spelling of a drawer inherits that drawer's sensitivity tier.
    @Test("add_tunnel_inherits_endpoint_tier_other_spelling", arguments: backends)
    func add_tunnel_inherits_endpoint_tier_other_spelling(_ backend: String) async throws {
        let h = try await lookupHarness(backend)
        try await plantLookupDrawer(h, id: vectorLower, tier: .restricted)
        let id = TestStorage.tid("tier-tunnel")
        _ = try await h.store.addTunnel(lookupTunnel(id, source: vectorUpper, target: secondUpper))
        let stored = try await h.store.getTunnel(id: id)
        #expect((((stored?.adjectiveBitmap ?? 0) >> 6) & 0x3f) == Int64(AdjectiveSensitivity.restricted.rawValue),
                "\(backend): the tunnel carries the lowercase-stored endpoint's tier")
    }
}
