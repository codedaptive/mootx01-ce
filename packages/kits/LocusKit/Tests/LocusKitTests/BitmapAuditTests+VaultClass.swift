import Foundation
import SubstrateTypes
import SQLite3
import Testing
@testable import LocusKit
// DO NOT REIMPLEMENT SUBSTRATE MATH: the primitives are conformance-gated across ports,
// so a local copy drifts. See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
import SubstrateLib

extension BitmapAuditTests {
    // MARK: - vault-class bit 30 is grow-only on gated writes

    /// A gated operational write whose value lacks bit 30 keeps a held mark
    /// (LOCUSKIT_SPEC § operationalBitmap bit 30).
    @Test("mutateOperational keeps a held vault-class bit 30 when the new value lacks it")
    func mutateOperationalKeepsVaultClass() async throws {
        let url = makeTempURL()
        let store = try await DrawerStore(storage: TestStorage.sqlite(url), now: TestInstant.now)
        let id = "11111111-1111-4111-8111-111111111111"
        let vault = DrawerFeatureFlags.isVaultClass.rawValue
        try await store.addDrawer(sampleDrawer(id: id, operationalBitmap: vault), now: TestInstant.now)
        // A value built from the feature region alone (bit 30 dropped).
        try await store.mutateOperational(drawerId: id, newOperational: DrawerFeatureFlags.isPinned.rawValue,
                                          changedBy: "test", now: t(1_700_000_100))
        let loaded = try #require(try await store.getDrawer(id: id))
        #expect(loaded.isVaultClass, "the held mark stays")
        #expect(loaded.hasFeatureFlag(.isPinned), "the requested change still lands")
        let events = try await auditEvents(store, id)
        #expect(events.last.map { $0.afterBitmaps.operational & vault != 0 } == true)
    }

    /// A gated operational write that moves an unmarked vault-import drawer
    /// (channel importedFile, actor not the JSON or palace importer) to
    /// another channel sets bit 30 rather than take it out of the rule.
    @Test("mutateOperational marks an unmarked vault-import drawer it moves off importedFile")
    func mutateOperationalMarksAVaultSourcedDrawer() async throws {
        let url = makeTempURL()
        let store = try await DrawerStore(storage: TestStorage.sqlite(url), now: TestInstant.now)
        let id = "22222222-2222-4222-8222-222222222222"
        try await store.addDrawer(sampleDrawer(id: id, operationalBitmap: Int64(CaptureChannel.importedFile.rawValue)), now: TestInstant.now)
        #expect(try await store.getDrawer(id: id)?.isVaultClass == false, "stored unmarked")
        try await store.mutateOperational(drawerId: id, newOperational: DrawerFeatureFlags.isPinned.rawValue,
                                          changedBy: "test", now: t(1_700_000_100))
        let loaded = try #require(try await store.getDrawer(id: id))
        #expect(loaded.captureChannel == .typed && loaded.isVaultClass, "moved off the channel, marked")
    }
}
