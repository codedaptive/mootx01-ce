import Foundation
import Testing
@testable import LocusKit

extension AssociationTests {
    // MARK: - Store round-trip

    /// Persist + fetch every field, including non-zero bitmaps and both
    /// optional drawer ids, through SQLite without truncation.
    @Test("addAssociation + getAssociation round-trip every field")
    func addGetRoundTrip() async throws {
        let (store, url) = try await makeStore()
        let a = sampleAssociation(
            sourceDrawerId: "d-src",
            targetDrawerId: "d-tgt",
            adjectiveBitmap: 0x0001,
            operationalBitmap: 0x4_3211,
            provenanceBitmap: 0xABCD
        )
        try await store.addAssociation(a)
        let loaded = try await store.getAssociation(id: a.id)
        #expect(loaded == a)
    }

    /// All three Int64 bitmap columns round-trip non-zero values
    /// byte-identically, with distinct bit regions per column so a swap in
    /// `associationFromRow` surfaces immediately.
    @Test("all bitmap columns round-trip byte-identically at non-zero values")
    func bitmapsByteIdentical() async throws {
        let (store, url) = try await makeStore()
        let a = sampleAssociation(
            adjectiveBitmap: 0x0021,
            operationalBitmap: 0x5_8001,
            provenanceBitmap: 0xABCD
        )
        try await store.addAssociation(a)
        let loaded = try await store.getAssociation(id: a.id)
        #expect(loaded?.adjectiveBitmap == 0x0021)
        #expect(loaded?.operationalBitmap == 0x5_8001)
        #expect(loaded?.provenanceBitmap == 0xABCD)
    }

    /// The full lattice anchor (udcCode + optional enrichment) survives the
    /// round-trip.
    @Test("lattice anchor (all four fields) round-trips")
    func latticeAnchorRoundTrip() async throws {
        let (store, url) = try await makeStore()
        let anchor = LatticeAnchor(
            udcCode: "547",
            udcFacets: "54",
            wikidataQID: "Q11351",
            wikidataQidsSecondary: "Q2329,Q11173"
        )
        let a = sampleAssociation(latticeAnchor: anchor)
        try await store.addAssociation(a)
        let loaded = try await store.getAssociation(id: a.id)
        #expect(loaded?.latticeAnchor == anchor)
    }

    // MARK: - Lattice anchor required (absent → error)

    /// An association with an empty `udcCode` is rejected before insert
    /// with `LocusKitError.invalidContent` — the cookbook §2.7 (I-16)
    /// every-row-has-an-anchor requirement, enforced at the store.
    @Test("addAssociation rejects an empty lattice anchor (cookbook §2.7)")
    func latticeAnchorRequired() async throws {
        let (store, url) = try await makeStore()
        let a = sampleAssociation(latticeAnchor: LatticeAnchor(udcCode: ""))
        await #expect(throws: LocusKitError.self) {
            try await store.addAssociation(a)
        }
        // The rejected association must not have landed.
        #expect(try await store.getAssociation(id: a.id) == nil)
    }
}
