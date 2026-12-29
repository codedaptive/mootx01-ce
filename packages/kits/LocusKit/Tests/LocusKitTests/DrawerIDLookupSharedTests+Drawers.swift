// DrawerIDLookupSharedTests+Drawers.swift

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import SubstrateLib
import SubstrateTypes
import Testing
@testable import LocusKit

extension DrawerIDLookupSharedTests {

    // MARK: - 1. Drawer reads

    /// `getDrawer(id:)` finds a row stored in the other spelling and returns its stored id and content.
    @Test("drawer_reads_match_other_spelling", arguments: backends)
    func drawer_reads_match_other_spelling(_ backend: String) async throws {
        for stored in [vectorUpper, vectorLower] {
            let other = stored == vectorUpper ? vectorLower : vectorUpper
            let h = try await lookupHarness(backend)
            try await plantLookupDrawer(h, id: stored, content: "held \(stored)")
            let found = try await h.store.getDrawer(id: other)
            #expect(found?.id == stored, "\(backend), stored \(stored): the other spelling finds the row")
            #expect(found?.content == "held \(stored)", "\(backend), stored \(stored): the content is unchanged")
            #expect(try await h.store.getDrawer(id: stored)?.id == stored,
                    "\(backend), stored \(stored): its own spelling still finds the row")
        }
    }

    /// Batch hydration finds a row stored in the other spelling at every hydration level,
    /// with the stored id and the level's content semantics.
    @Test("drawer_hydration_reads_match_other_spelling", arguments: backends)
    func drawer_hydration_reads_match_other_spelling(_ backend: String) async throws {
        for level in [HydrationLevel.full, .structured, .bitmapOnly] {
            let h = try await lookupHarness(backend)
            try await plantLookupDrawer(h, id: vectorLower, content: "held")
            let found = try await h.store.getDrawers(ids: [vectorUpper], hydrationLevel: level)
            #expect(found.map(\.id) == [vectorLower], "\(backend) \(level): the upper request finds the lower row")
            let expected = level == .full ? "held" : ""
            #expect(found.first?.content == expected, "\(backend) \(level): content keeps the level's semantics")
        }
        let h = try await lookupHarness(backend)
        try await plantLookupDrawer(h, id: vectorLower, content: "held")
        #expect(try await h.store.getDrawers(ids: [vectorUpper]).map(\.id) == [vectorLower],
                "\(backend): the bare batch read finds the lower row")
    }

    /// `lineageChain(for:)` loads the first row by its other spelling and returns every row of the lineage.
    @Test("lineage_reads_match_other_spelling", arguments: backends)
    func lineage_reads_match_other_spelling(_ backend: String) async throws {
        let h = try await lookupHarness(backend)
        let lineage = "5c6d7e8f-9a0b-4c1d-8e2f-3a4b5c6d7e8f"
        try await plantLookupDrawer(h, id: vectorLower)
        try await plantLookupDrawer(h, id: secondUpper)
        // Rust wrote the first lineage lowercase, Swift the second uppercase.
        try await setLookupColumn(h.base, "drawers", idColumn: "id", id: vectorLower,
                                  "lineageID", .text(lineage.lowercased()))
        try await setLookupColumn(h.base, "drawers", idColumn: "id", id: secondUpper,
                                  "lineageID", .text(lineage.uppercased()))
        let chain = try await h.store.lineageChain(for: vectorUpper)
        #expect(Set(chain) == [vectorLower, secondUpper], "\(backend): the upper request loads the lower row's lineage")
    }

    // MARK: - 2. Drawer writes

    /// Each bitmap, derived-flag, subject and dataset write, requested in uppercase,
    /// changes the lowercase row it finds and adds no second row. A state write is not covered here.
    @Test("drawer_writes_preserve_stored_spelling", arguments: backends)
    func drawer_writes_preserve_stored_spelling(_ backend: String) async throws {
        for op in LookupDrawerWrite.allCases {
            let h = try await lookupHarness(backend)
            try await plantLookupDrawer(h, id: vectorLower)
            let before = try await lookupRows(h.base, "drawers", "id", [vectorUpper, vectorLower])
            let changed = try await op.run(h.store, vectorUpper)
            let after = try await lookupRows(h.base, "drawers", "id", [vectorUpper, vectorLower])
            #expect(changed == 1, "\(backend) \(op): the upper request finds the lower-stored row")
            #expect(after.count == 1, "\(backend) \(op): the write adds no second physical row")
            #expect(after.first?["id"] == TypedValue.text(vectorLower), "\(backend) \(op): the stored spelling is kept")
            #expect(after != before, "\(backend) \(op): the stored row is the one written")
        }
    }

    /// With both physical spellings present, an ordinary write changes only the copy its id names.
    @Test("drawer_write_exact_copy_wins_with_two_spellings", arguments: backends)
    func drawer_write_exact_copy_wins_with_two_spellings(_ backend: String) async throws {
        let h = try await lookupHarness(backend)
        try await plantLookupDrawer(h, id: vectorUpper, content: "upper body")
        try await plantLookupDrawer(h, id: vectorLower, content: "lower body")
        let upperBefore = try await lookupRows(h.base, "drawers", "id", [vectorUpper])
        let lowerBefore = try await lookupRows(h.base, "drawers", "id", [vectorLower])
        #expect(try await h.store.setSpanIndexed(drawerId: vectorLower, now: lookupEpoch) == 1,
                "\(backend): the lowercase request changes one row")
        let upperAfter = try await lookupRows(h.base, "drawers", "id", [vectorUpper])
        let lowerAfter = try await lookupRows(h.base, "drawers", "id", [vectorLower])
        #expect(upperAfter == upperBefore, "\(backend): the uppercase copy is untouched by the lowercase write")
        #expect(lowerAfter != lowerBefore, "\(backend): the lowercase copy is the one written")
        #expect(try await h.store.setSSCFacts("upper facts", for: vectorUpper, now: lookupEpoch) == 1,
                "\(backend): the uppercase request changes one row")
        #expect(try await lookupRows(h.base, "drawers", "id", [vectorLower]) == lowerAfter,
                "\(backend): the lowercase copy is untouched by the uppercase write")
    }

    /// A single read with two physical copies returns the copy named exactly, then the uppercase copy, then the lowercase.
    @Test("drawer_read_priority_exact_then_upper_then_lower", arguments: backends)
    func drawer_read_priority_exact_then_upper_then_lower(_ backend: String) async throws {
        let h = try await lookupHarness(backend)
        try await plantLookupDrawer(h, id: vectorUpper, content: "upper body")
        try await plantLookupDrawer(h, id: vectorLower, content: "lower body")
        #expect(try await h.store.getDrawer(id: vectorLower)?.content == "lower body",
                "\(backend): the exact lowercase text reads its own copy")
        #expect(try await h.store.getDrawer(id: vectorUpper)?.content == "upper body",
                "\(backend): the exact uppercase text reads its own copy")
        #expect(try await h.store.getDrawer(id: vectorMixed)?.content == "upper body",
                "\(backend): a mixed spelling reads the uppercase copy before the lowercase copy")
    }

    // MARK: - 3. Batched reads

    /// A frontier of 460 ids, half stored in each spelling, is found in full. Its 920 spellings
    /// cross the 900-value statement bound, so the expansion must happen before the chunking.
    @Test("batched_reads_expand_before_chunking", arguments: backends)
    func batched_reads_expand_before_chunking(_ backend: String) async throws {
        let h = try await lookupHarness(backend)
        let ids = (0..<460).map { TestStorage.tid("frontier-\($0)") }
        // The size is the point; the 460 rows are filed in one capture
        // transaction, each stored under its own spelling as a single plant would.
        var frontier: [Drawer] = []
        for (index, id) in ids.enumerated() {
            frontier.append(lookupDrawer(h, id: index.isMultiple(of: 2) ? id.uppercased() : id))
        }
        try await h.store.insertCaptureBatch(frontier, now: lookupEpoch)
        let swiftSpelled = ids.map { $0.uppercased() }
        let found = try await h.store.getDrawers(ids: swiftSpelled)
        #expect(found.count == 460, "\(backend): every uppercase request finds its row in either spelling")
        #expect(Set(found.map(\.id)).count == found.count, "\(backend): no row is returned twice")
        let repeated = try await h.store.getDrawers(ids: swiftSpelled + ids)
        #expect(repeated.count == 460 && Set(repeated.map(\.id)).count == 460,
                "\(backend): both spellings of every id return each physical row once")
    }
}
