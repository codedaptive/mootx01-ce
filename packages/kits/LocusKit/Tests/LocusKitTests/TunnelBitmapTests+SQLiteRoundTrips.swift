// TunnelBitmapTests+SQLiteRoundTrips.swift: the SQLite round-trip tests of TunnelBitmapTests.

import Foundation
import Testing
@testable import LocusKit

extension TunnelBitmapTests {

    // MARK: - SQLite round-trips

    @Test("addTunnel + getTunnel round-trips kind_id .supersedes")
    func kindSupersedesRoundTrip() async throws {
        let store = try await DrawerStore(storage: TestStorage.sqlite(freshStoreURL()), now: TestInstant.now)
        let original = Tunnel(
            id: "t-supersedes",
            sourceWing: "w", sourceRoom: "r",
            targetWing: "w2", targetRoom: "r2",
            label: "supersedes",
            kind: .supersedes,
            addedBy: "bilby", filedAt: t(1_700_000_000)
        )
        try await store.addTunnel(original)
        let loaded = try #require(try await store.getTunnel(id: original.id))
        #expect(loaded.kind == .supersedes)
    }

    @Test("addTunnel + getTunnel round-trips default kind_id .references")
    func kindDefaultsRoundTrip() async throws {
        let store = try await DrawerStore(storage: TestStorage.sqlite(freshStoreURL()), now: TestInstant.now)
        let original = Tunnel(
            id: "t-default",
            sourceWing: "w", sourceRoom: "r",
            targetWing: "w2", targetRoom: "r2",
            label: "any",
            addedBy: "bilby", filedAt: t(1_700_000_000)
        )
        try await store.addTunnel(original)
        let loaded = try #require(try await store.getTunnel(id: original.id))
        #expect(loaded.kind == .references)
    }

    @Test("addTunnel + getTunnel round-trips adjectiveBitmap 0x3000")
    func adjectiveBitmapRoundTrip() async throws {
        let store = try await DrawerStore(storage: TestStorage.sqlite(freshStoreURL()), now: TestInstant.now)
        let original = Tunnel(
            id: "t-adj",
            sourceWing: "w", sourceRoom: "r",
            targetWing: "w2", targetRoom: "r2",
            label: "x",
            adjectiveBitmap: 0x3000,
            addedBy: "bilby", filedAt: t(1_700_000_000)
        )
        try await store.addTunnel(original)
        let loaded = try #require(try await store.getTunnel(id: original.id))
        #expect(loaded.adjectiveBitmap == 0x3000)
    }

    @Test("addTunnel + getTunnel round-trips operationalBitmap 0x0801")
    func operationalBitmapRoundTrip() async throws {
        // 0x0801 = strength .strong (raw 4 at bits 9–11, which is bit 11 alone)
        // | direction .bidirectional (raw 1 at bit 0). Bit 10 alone would decode
        // as strength .normal (raw 2).
        let store = try await DrawerStore(storage: TestStorage.sqlite(freshStoreURL()), now: TestInstant.now)
        let original = Tunnel(
            id: "t-op",
            sourceWing: "w", sourceRoom: "r",
            targetWing: "w2", targetRoom: "r2",
            label: "x",
            operationalBitmap: 0x0801,
            addedBy: "bilby", filedAt: t(1_700_000_000)
        )
        try await store.addTunnel(original)
        let loaded = try #require(try await store.getTunnel(id: original.id))
        #expect(loaded.operationalBitmap == 0x0801)
    }

    @Test("addTunnel + getTunnel round-trips provenanceBitmap 0x14")
    func provenanceBitmapRoundTrip() async throws {
        let store = try await DrawerStore(storage: TestStorage.sqlite(freshStoreURL()), now: TestInstant.now)
        let original = Tunnel(
            id: "t-prov",
            sourceWing: "w", sourceRoom: "r",
            targetWing: "w2", targetRoom: "r2",
            label: "x",
            provenanceBitmap: 0x14,
            addedBy: "bilby", filedAt: t(1_700_000_000)
        )
        try await store.addTunnel(original)
        let loaded = try #require(try await store.getTunnel(id: original.id))
        #expect(loaded.provenanceBitmap == 0x14)
    }

    @Test("addTunnel + getTunnel defaults all three bitmaps to 0")
    func defaultZeroBitmaps() async throws {
        let store = try await DrawerStore(storage: TestStorage.sqlite(freshStoreURL()), now: TestInstant.now)
        let original = Tunnel(
            id: "t-zero",
            sourceWing: "w", sourceRoom: "r",
            targetWing: "w2", targetRoom: "r2",
            label: "x",
            addedBy: "bilby", filedAt: t(1_700_000_000)
        )
        try await store.addTunnel(original)
        let loaded = try #require(try await store.getTunnel(id: original.id))
        #expect(loaded.adjectiveBitmap == 0)
        #expect(loaded.operationalBitmap == 0)
        #expect(loaded.provenanceBitmap == 0)
    }

    @Test("addTunnel persists kind, adjective, operational, provenance together")
    func allFourFieldsTogether() async throws {
        let store = try await DrawerStore(storage: TestStorage.sqlite(freshStoreURL()), now: TestInstant.now)
        let original = Tunnel(
            id: "t-all",
            sourceWing: "w", sourceRoom: "r",
            targetWing: "w2", targetRoom: "r2",
            label: "x",
            kind: .validates,
            adjectiveBitmap: 0x3000,
            operationalBitmap: 0x0801,
            provenanceBitmap: 0x14,
            addedBy: "bilby", filedAt: t(1_700_000_000)
        )
        try await store.addTunnel(original)
        let loaded = try #require(try await store.getTunnel(id: original.id))
        #expect(loaded.kind == .validates)
        #expect(loaded.adjectiveBitmap == 0x3000)
        #expect(loaded.operationalBitmap == 0x0801)
        #expect(loaded.provenanceBitmap == 0x14)
    }
}
