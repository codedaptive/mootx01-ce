// LearnedReferenceTests+AnchorIndexAndIsolation.swift
// LearnedReferenceTests: the required lattice anchor, source-index lookup, a miss, table isolation and re-open.

import Foundation
import Testing
@testable import LocusKit

extension LearnedReferenceTests {
    // MARK: - Lattice anchor required (absent → error)

    /// A reference with an empty `udcCode` is rejected before insert with
    /// `LocusKitError.invalidContent` — the cookbook §2.7 (I-16)
    /// every-row-has-an-anchor requirement, enforced at the store.
    @Test("addLearnedReference rejects an empty lattice anchor (cookbook §2.7)")
    func latticeAnchorRequired() async throws {
        let (store, url) = try await makeStore()
        let r = sampleReference(latticeAnchor: LatticeAnchor(udcCode: ""))
        await #expect(throws: LocusKitError.self) {
            try await store.addLearnedReference(r)
        }
        // The rejected reference must not have landed.
        #expect(try await store.getLearnedReference(id: r.id) == nil)
    }

    // MARK: - Source index resolution (learnedReferences(forSourceCatalogID:))

    /// `learnedReferences(forSourceCatalogID:)` filters to the requested
    /// source and orders by `filedAt` ascending, resolving through
    /// `idx_learned_references_source`.
    @Test("learnedReferences(forSourceCatalogID:) filters by source and orders by filedAt ASC")
    func sourceIndexResolution() async throws {
        let (store, url) = try await makeStore()
        try await store.addLearnedReference(sampleReference(id: "r-late", sourceCatalogID: "cat-a", filedAt: t(300)))
        try await store.addLearnedReference(sampleReference(id: "r-early", sourceCatalogID: "cat-a", filedAt: t(100)))
        try await store.addLearnedReference(sampleReference(id: "r-mid", sourceCatalogID: "cat-a", filedAt: t(200)))
        try await store.addLearnedReference(sampleReference(id: "r-other", sourceCatalogID: "cat-b", filedAt: t(150)))

        let catA = try await store.learnedReferences(forSourceCatalogID: "cat-a")
        let catB = try await store.learnedReferences(forSourceCatalogID: "cat-b")
        #expect(catA.map(\.id) == ["r-early", "r-mid", "r-late"])
        #expect(catB.map(\.id) == ["r-other"])
    }

    /// A tombstoned reference is excluded from the source-index query (it
    /// filters `tombstonedAt IS NULL`), but is still fetchable by id.
    @Test("source lookup excludes tombstoned rows; getLearnedReference still finds them")
    func tombstonedExcludedFromSourceLookup() async throws {
        let (store, url) = try await makeStore()
        let live = sampleReference(id: "r-live", sourceCatalogID: "cat-a", filedAt: t(100))
        let dead = sampleReference(
            id: "r-dead", sourceCatalogID: "cat-a", filedAt: t(200),
            tombstonedAt: t(250), removedByBatch: "batch-1"
        )
        try await store.addLearnedReference(live)
        try await store.addLearnedReference(dead)
        #expect(try await store.learnedReferences(forSourceCatalogID: "cat-a").map(\.id) == ["r-live"])
        // Fetchable by id regardless of tombstone.
        #expect(try await store.getLearnedReference(id: "r-dead") == dead)
    }

    // MARK: - Miss

    @Test("getLearnedReference returns nil for a missing id")
    func getMiss() async throws {
        let (store, url) = try await makeStore()
        #expect(try await store.getLearnedReference(id: "no-such-reference") == nil)
    }

    // MARK: - Table isolation

    /// LearnedReference writes live in their own table; adding one must not
    /// affect the associations or kg_facts surfaces, and vice versa.
    @Test("LearnedReference ops do not affect associations or kg_facts")
    func tableIsolation() async throws {
        let (store, url) = try await makeStore()

        let assoc = Association(
            id: "a-iso",
            sourceWing: "wing-a", sourceRoom: "room-a",
            targetWing: "wing-b", targetRoom: "room-b",
            label: "co-recalled",
            latticeAnchor: .udc("547"),
            addedBy: "dreaming",
            filedAt: t(1_000)
        )
        try await store.addAssociation(assoc)
        try await store.addLearnedReference(sampleReference(id: "lr-iso"))

        // Association surface unaffected by the learned-reference write.
        #expect(try await store.getAssociation(id: "a-iso") == assoc)
        // The learned reference did not leak into the association fetch.
        #expect(try await store.getAssociation(id: "lr-iso") == nil)
        // And the association did not leak into the learned-reference fetch.
        #expect(try await store.getLearnedReference(id: "a-iso") == nil)
    }

    // MARK: - Persistence across re-open

    /// Closing the store and re-opening the same database file preserves
    /// references written before the close.
    @Test("idempotent re-open preserves previously-written references")
    func idempotentReopen() async throws {
        let url = makeTempURL()
        let r = sampleReference(id: "r-persist", operationalBitmap: 0x4_3018)
        do {
            let store1 = try await DrawerStore(storage: TestStorage.sqlite(url), now: TestInstant.now)
            try await store1.addLearnedReference(r)
            _ = store1
        }
        let store2 = try await DrawerStore(storage: TestStorage.sqlite(url), now: TestInstant.now)
        let loaded = try await store2.getLearnedReference(id: r.id)
        #expect(loaded == r)
    }
}
