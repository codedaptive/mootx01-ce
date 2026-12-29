import Foundation
import PersistenceKit
import SubstrateTypes
import Testing
@testable import LocusKit

extension DrawerStoreTests {
    // MARK: - Adjective bitmap persistence

    /// Round-trip a non-trivial adjective bitmap through insert and fetch.
    /// `0x40400` is the canonical test bitmap: state=active(0) |
    /// sensitivity=elevated(16<<6) | trust=observed(1<<18).
    /// Capture's initial state must be active or pending (single-maker HLC and
    /// event integrity): genesis cannot start contested, which arises only
    /// through the contest verb.
    @Test("addDrawer persists adjectiveBitmap and fetch returns it byte-for-byte")
    func adjectiveBitmapRoundTrip() async throws {
        let (store, url) = try await makeStore()
        let d = Drawer(
            id: TestStorage.tid("ab-1"), content: "c", parentNodeId: "test-parent",
            addedBy: "b", filedAt: t(1), embeddingModelID: "m",
            adjectiveBitmap: 0x40400
        )
        try await store.addDrawer(d, now: TestInstant.now)
        let loaded = try await store.getDrawer(id: TestStorage.tid("ab-1"))
        #expect(loaded?.adjectiveBitmap == 0x40400)
    }

    /// A drawer constructed without an explicit `adjectiveBitmap`
    /// argument round-trips with the column-default value of 0.
    @Test("addDrawer persists default adjectiveBitmap = 0")
    func adjectiveBitmapDefaultZero() async throws {
        let (store, url) = try await makeStore()
        try await store.addDrawer(sampleDrawer(id: "ab-default"), now: TestInstant.now)
        let loaded = try await store.getDrawer(id: TestStorage.tid("ab-default"))
        #expect(loaded?.adjectiveBitmap == 0)
    }

    // MARK: - Operational bitmap persistence

    /// Round-trip a non-trivial operational bitmap through insert and fetch.
    /// `0x42` is the canonical test bitmap: captureChannel=ocr(2) |
    /// contentKind=code(1<<6) = 0x42. drawerValues uses the struct's
    /// operationalBitmap directly, with no OR-in of bit 27. Estate capture keeps
    /// only the `captureMask` bits of a frame's flags, so a derived bit such as
    /// bit 27 is dropped before addDrawer; tests that call addDrawer directly get
    /// exactly what they pass.
    @Test("addDrawer persists operationalBitmap and fetch returns it byte-for-byte")
    func operationalBitmapRoundTrip() async throws {
        let (store, url) = try await makeStore()
        let d = Drawer(
            id: TestStorage.tid("ob-1"), content: "c", parentNodeId: "test-parent",
            addedBy: "b", filedAt: t(1), embeddingModelID: "m",
            operationalBitmap: 0x42
        )
        try await store.addDrawer(d, now: TestInstant.now)
        let loaded = try await store.getDrawer(id: TestStorage.tid("ob-1"))
        // Stored value is exactly what was passed in the struct; bit 27 is not
        // ORed in by drawerValues.
        #expect(loaded?.operationalBitmap == 0x42)
    }

    /// A drawer constructed without an explicit `operationalBitmap` argument
    /// is stored with whatever is in the struct (default = 0); no write path
    /// ORs bits into it at insert.
    @Test("addDrawer persists default operationalBitmap = 0")
    func operationalBitmapDefaultZero() async throws {
        let (store, url) = try await makeStore()
        try await store.addDrawer(sampleDrawer(id: "ob-default"), now: TestInstant.now)
        let loaded = try await store.getDrawer(id: TestStorage.tid("ob-default"))
        // Struct has operationalBitmap = 0; drawerValues stores it as-is.
        #expect(loaded?.operationalBitmap == 0)
    }
}
