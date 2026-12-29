// DrawerIDLookupSharedTests+InboundAndIdentity.swift

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import SubstrateLib
import SubstrateTypes
import Testing
@testable import LocusKit

extension DrawerIDLookupSharedTests {

    // MARK: - 10. Inbound lookups

    /// An inbound drawer row whose id is the other spelling of a held drawer keeps this device's local
    /// bits, read from the held row. The check reads every row in either spelling, so it does not
    /// assume where the arrival is written.
    @Test("inbound_lookups_match_other_spelling", arguments: backends)
    func inbound_lookups_match_other_spelling(_ backend: String) async throws {
        let base = lookupBase(backend)
        try await base.open(schema: SchemaDeclaration(kitID: "drawer-id-lookup-inbound", version: 1, tables: [
            TableDeclaration(name: "drawers", columns: [
                ColumnDeclaration(name: "id", type: .text, nullable: false),
                ColumnDeclaration(name: "content", type: .text, nullable: false),
                ColumnDeclaration(name: "operationalBitmap", type: .bitmap, nullable: false)],
                primaryKey: ["id"]),
        ]))
        let spanned = DrawerFeatureFlags.spanIndexed.rawValue
        let mask = InboundDeviceLocalBits.drawerMask
        _ = try await base.rowStore.insert(table: "drawers", values: [
            "id": .text(vectorUpper), "content": .text("note"), "operationalBitmap": .bitmap(spanned),
        ])
        let inbound = InboundSyncStorage(wrapping: base, now: TestInstant.clock)
        _ = try await inbound.rowStore.insertSync(table: "drawers", values: [
            "id": .text(vectorLower), "content": .text("note"), "operationalBitmap": .bitmap(mask),
        ])
        let rows = try await lookupRows(base, "drawers", "id", [vectorUpper, vectorLower])
        #expect(!rows.isEmpty, "\(backend): the arrival is stored")
        for row in rows {
            #expect(lookupBits(row["operationalBitmap"]) & mask == spanned,
                    "\(backend): every row for the drawer keeps this device's local bit")
        }
    }

    // MARK: - 11. Source identity joins

    @Test("non_uuid_ids_remain_byte_exact", arguments: backends)
    func non_uuid_ids_remain_byte_exact(_ backend: String) async throws {
        let h = try await lookupHarness(backend)
        let id = TestStorage.tid("room-byte-exact")
        _ = try await h.store.addTunnel(lookupTunnel(id, source: "Room-A", target: vectorUpper))
        #expect(try await h.store.activeTunnelsFrom(drawerId: "room-a").isEmpty,
                "\(backend): the lowercase spelling of a non-UUID id does not match")
        #expect(try await h.store.activeTunnelsFrom(drawerId: "Room-A").map(\.id) == [id],
                "\(backend): the exact non-UUID text matches")
    }

    /// The shared multi-spelling union keeps two canonically equivalent texts that differ in their
    /// UTF-8 bytes. Swift's String equality would merge them, so the union must compare bytes.
    @Test("non_uuid_union_keeps_utf8_distinct_spellings")
    func non_uuid_union_keeps_utf8_distinct_spellings() {
        let composed = "caf\u{E9}", decomposed = "cafe\u{301}"
        let union = LocusID.spellings([composed, decomposed])
        #expect(union.map { Array($0.utf8) } == [Array(composed.utf8), Array(decomposed.utf8)],
                "two UTF-8-distinct non-UUID ids are both kept, in first-seen order")
    }

    /// An active-touching probe that carries both UTF-8 spellings of one non-UUID id reaches the
    /// tunnel stored under the decomposed spelling. This gate runs on SQLite only, whose text
    /// comparison is byte-exact; it does not test InMemory's comparison.
    @Test("non_uuid_touching_probe_keeps_utf8_distinct_spellings")
    func non_uuid_touching_probe_keeps_utf8_distinct_spellings() async throws {
        let composed = "caf\u{E9}", decomposed = "cafe\u{301}"
        let h = try await lookupHarness("SQLite")
        let id = TestStorage.tid("decomposed-touch")
        _ = try await h.store.addTunnel(lookupTunnel(id, source: decomposed, target: vectorUpper))
        let found = try await h.store.activeTunnels(kinds: [.references], touching: [composed, decomposed],
                                                    direction: .outgoing)
        #expect(found.map(\.id) == [id], "the decomposed spelling is probed and found, not merged into the composed one")
    }
}
