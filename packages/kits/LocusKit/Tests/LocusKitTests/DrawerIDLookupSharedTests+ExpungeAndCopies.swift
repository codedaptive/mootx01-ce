// DrawerIDLookupSharedTests+ExpungeAndCopies.swift

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import SubstrateLib
import SubstrateTypes
import Testing
@testable import LocusKit

extension DrawerIDLookupSharedTests {

    // MARK: - 13. Expunge across spellings

    /// An expunge's lineage walk reaches a sibling stored in the other spelling of the target's UUID.
    /// An admitted copy is scrubbed. A copy above the caller's unlock is skipped: left byte-identical
    /// and counted. The unlock is never bypassed. The erasure ledger holds one row for the drawer, under the
    /// head's spelling.
    @Test("expunge_scrubs_other_uuid_copy_with_guards", arguments: backends)
    func expunge_scrubs_other_uuid_copy_with_guards(_ backend: String) async throws {
        let lineage = "6d7e8f9a-0b1c-4d2e-8f3a-4b5c6d7e8f9a"
        // An accessible sibling: the uppercase target is expunged and the lowercase copy is scrubbed.
        let h = try await lookupHarness(backend)
        try await plantLookupDrawer(h, id: vectorUpper, content: "target")
        try await plantLookupDrawer(h, id: vectorLower, content: "sibling")
        try await linkLookupLineage(h.base, lineage, upper: vectorUpper, lower: vectorLower)
        let scrubbed = try await h.store.expungeGated(
            drawerId: vectorUpper, changedBy: "test", now: lookupEpoch.addingTimeInterval(300),
            sensitivityCeiling: .elevated)
        #expect(scrubbed.scrubbedIDs.contains(vectorLower), "\(backend): the lowercase sibling is walked and scrubbed")
        #expect(try await lookupRows(h.base, "drawers", "id", [vectorLower]).first?["content"] == TypedValue.text(""),
                "\(backend): the lowercase sibling's content is cleared")
        let ledger = try await lookupRows(h.base, "erasure_ledger", "drawer_id", [vectorUpper, vectorLower])
        #expect(ledger.count == 1, "\(backend): the ledger holds one row for the drawer across both spellings")
        #expect(ledger.first?["drawer_id"] == TypedValue.text(vectorUpper),
                "\(backend): the ledger row carries the head's spelling; the walked lowercase copy adds none")

        // A copy above the unlock: the lowercase target is expunged and the restricted uppercase copy is left alone.
        let g = try await lookupHarness(backend)
        try await plantLookupDrawer(g, id: vectorUpper, content: "above the unlock", tier: .restricted)
        try await plantLookupDrawer(g, id: vectorLower, content: "target")
        try await linkLookupLineage(g.base, lineage, upper: vectorUpper, lower: vectorLower)
        let before = try await lookupRows(g.base, "drawers", "id", [vectorUpper])
        let guarded = try await g.store.expungeGated(
            drawerId: vectorLower, changedBy: "test", now: lookupEpoch.addingTimeInterval(300),
            sensitivityCeiling: .elevated)
        #expect(try await lookupRows(g.base, "drawers", "id", [vectorUpper]) == before,
                "\(backend): the copy above the unlock stays byte-identical")
        #expect(guarded.skippedAboveUnlock == 1, "\(backend): the copy above the unlock is skipped and counted")
    }

    // MARK: - 14. Outline ancestors with two competing edges

    /// Two parent edges from one child, one stored in each spelling, lead each caller to its exact edge.
    /// The edges are planted through the row store, since the public one-parent guard refuses a second edge.
    @Test("outline_ancestor_prefers_exact_endpoint_spelling", arguments: backends)
    func outline_ancestor_prefers_exact_endpoint_spelling(_ backend: String) async throws {
        let h = try await lookupHarness(backend)
        let lowerEdge = TestStorage.tid("ancestor-lower-edge"), upperEdge = TestStorage.tid("ancestor-upper-edge")
        _ = try await h.store.addTunnel(lookupTunnel(lowerEdge, source: vectorLower, target: secondLower))
        _ = try await h.store.addTunnel(lookupTunnel(upperEdge, source: vectorUpper, target: secondUpper))
        let parentKind = Int64(TunnelKind.parent.rawValue)
        try await setLookupColumn(h.base, "tunnels", idColumn: "id", id: lowerEdge, "kind_id", .int(parentKind))
        try await setLookupColumn(h.base, "tunnels", idColumn: "id", id: upperEdge, "kind_id", .int(parentKind))
        #expect(try await h.store.outlineAncestors(of: vectorLower) == [secondLower],
                "\(backend): the lowercase child walks to its own lowercase-sourced parent edge")
        #expect(try await h.store.outlineAncestors(of: vectorUpper) == [secondUpper],
                "\(backend): the uppercase child walks to its own uppercase-sourced parent edge")
    }

    // MARK: - 15. Source identity with two physical copies

    @Test("uuid_typed_inmemory_drawer_remains_readable")
    func uuid_typed_inmemory_drawer_remains_readable() async throws {
        let h = try await lookupHarness("InMemory")
        try await plantLookupDrawer(h, id: vectorUpper, content: "typed id")
        let typed = try #require(UUID(uuidString: vectorUpper))
        _ = try await h.base.rowStore.update(table: "drawers", values: ["id": .uuid(typed)],
                                             where: .eq(Column(table: "drawers", name: "id"), .text(vectorUpper)))
        let found = try await h.store.getDrawer(id: vectorUpper)
        #expect(found?.content == "typed id", "the uppercase text reads the UUID-typed row")
        #expect(found?.id == vectorUpper, "the id is returned as its uppercase text")
    }
}

/// Links two physical copies to one lineage, each in its own spelling.
private func linkLookupLineage(_ base: any Storage, _ lineage: String, upper: String, lower: String) async throws {
    try await setLookupColumn(base, "drawers", idColumn: "id", id: upper, "lineageID", .text(lineage.uppercased()))
    try await setLookupColumn(base, "drawers", idColumn: "id", id: lower, "lineageID", .text(lineage.lowercased()))
}
