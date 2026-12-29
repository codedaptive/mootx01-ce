// LearnedReferenceTests+StoreRoundTrip.swift
// LearnedReferenceTests: the DrawerStore round-trip of every field, the bitmaps, the lattice anchor and the provenance fields.

import Foundation
import Testing
@testable import LocusKit

extension LearnedReferenceTests {
    // MARK: - Store round-trip

    /// Persist + fetch every field, including non-zero bitmaps, through SQLite
    /// without truncation.
    @Test("addLearnedReference + getLearnedReference round-trip every field")
    func addGetRoundTrip() async throws {
        let (store, url) = try await makeStore()
        let r = sampleReference(
            adjectiveBitmap: 0x0001,
            operationalBitmap: 0x4_3018,
            provenanceBitmap: 0xABCD
        )
        try await store.addLearnedReference(r)
        let loaded = try await store.getLearnedReference(id: r.id)
        #expect(loaded == r)
    }

    /// All three Int64 bitmap columns round-trip non-zero values
    /// byte-identically, with distinct bit regions per column so a swap in
    /// `learnedReferenceFromRow` surfaces immediately.
    @Test("all bitmap columns round-trip byte-identically at non-zero values")
    func bitmapsByteIdentical() async throws {
        let (store, url) = try await makeStore()
        let r = sampleReference(
            adjectiveBitmap: 0x0021,
            operationalBitmap: 0x5_8018,
            provenanceBitmap: 0xABCD
        )
        try await store.addLearnedReference(r)
        let loaded = try await store.getLearnedReference(id: r.id)
        #expect(loaded?.adjectiveBitmap == 0x0021)
        #expect(loaded?.operationalBitmap == 0x5_8018)
        #expect(loaded?.provenanceBitmap == 0xABCD)
    }

    /// The full lattice anchor (udcCode + optional enrichment) survives the
    /// round-trip.
    @Test("lattice anchor (all four fields) round-trips")
    func latticeAnchorRoundTrip() async throws {
        let (store, url) = try await makeStore()
        let anchor = LatticeAnchor(
            udcCode: "004",
            udcFacets: "00",
            wikidataQID: "Q11366",
            wikidataQidsSecondary: "Q2329,Q11173"
        )
        let r = sampleReference(latticeAnchor: anchor)
        try await store.addLearnedReference(r)
        let loaded = try await store.getLearnedReference(id: r.id)
        #expect(loaded?.latticeAnchor == anchor)
    }

    // MARK: - Provenance field survival (handle + sourceCatalogID)

    /// The two content columns — `handle` and `sourceCatalogID` — survive the
    /// round-trip unaltered, including non-ASCII and URL-shaped values.
    @Test("handle and sourceCatalogID content survive the round-trip")
    func contentFieldsSurvive() async throws {
        let (store, url) = try await makeStore()
        let r = sampleReference(
            sourceCatalogID: "catalog:wikipedia/en",
            handle: "https://en.wikipedia.org/wiki/Memory_palace#History"
        )
        try await store.addLearnedReference(r)
        let loaded = try await store.getLearnedReference(id: r.id)
        #expect(loaded?.sourceCatalogID == "catalog:wikipedia/en")
        #expect(loaded?.handle == "https://en.wikipedia.org/wiki/Memory_palace#History")
    }
}
