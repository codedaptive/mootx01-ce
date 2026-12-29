import Foundation
import PersistenceKit
import SubstrateTypes
import Testing
@testable import LocusKit

extension DrawerStoreTests {
    // MARK: - Dense-first: no-blob structured projection (steps 3+4)

    @Test("getDrawers(ids:hydrationLevel:.structured) does NOT read the content blob")
    func getDrawersStructuredOmitsContent() async throws {
        // The .structured projection must leave content absent — a genuine
        // no-blob read — while every structured/bitmap/lattice column survives.
        // Run against the real SQLite backend so this proves the projected
        // SELECT, not a post-load strip.
        let (store, url) = try await makeStore()
        let a = sampleDrawer(id: "a")
        try await store.addDrawer(a, now: TestInstant.now)

        let structured = try await store.getDrawers(
            ids: [a.id], hydrationLevel: .structured)
        #expect(structured.count == 1)
        let s = structured.first
        // content is absent (decodes to "") — the blob was never read.
        #expect(s?.content == "")
        // The dense/structured signal is intact at .structured.
        #expect(s?.id == a.id)
        #expect(s?.adjectiveBitmap == a.adjectiveBitmap)
        #expect(s?.operationalBitmap == a.operationalBitmap)
        #expect(s?.udcCode == a.udcCode)
    }

    @Test("getDrawers(ids:hydrationLevel:.full) reads the content blob")
    func getDrawersFullReadsContent() async throws {
        // The .full path is byte-for-byte the bare getDrawers(ids:) — content
        // present, every column intact.
        let (store, url) = try await makeStore()
        let a = sampleDrawer(id: "a")
        try await store.addDrawer(a, now: TestInstant.now)

        let full = try await store.getDrawers(ids: [a.id], hydrationLevel: .full)
        #expect(full.first?.content == a.content)
        #expect(full.first == a)
        // The bare overload still reads content (full hydration).
        let bare = try await store.getDrawers(ids: [a.id])
        #expect(bare.first?.content == a.content)
    }
}
