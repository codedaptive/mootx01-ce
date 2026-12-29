import Testing
import SubstrateTypes
import Foundation
@testable import LocusKit

extension CaptureTunnelTests {
    // MARK: - DrawerFeatureFlags round-trip tests

    /// Default frame produces no feature flags; bits 12–23 of the
    /// operational bitmap are all zero.
    @Test("default featureFlags produces zero feature bits in operationalBitmap")
    func featureFlagsDefault() async throws {
        let estate = try await makeEstate()
        let drawer = try await estate.capture(drawerFrameWithFlags(
            content: "plain drawer", flags: []), now: Date(timeIntervalSince1970: 1_700_000_000))
        let loaded = try #require(try await estate._peekDrawer(id: drawer.id))
        #expect(loaded.operationalBitmap & 0xFFF000 == 0)
        #expect(loaded.featureFlags == [])
    }

    /// `[.hasLinks, .hasAttachments]` round-trips through capture and the
    /// persisted drawer has both flags set; the bits 12–23 contain exactly
    /// `(1 << 15) | (1 << 12)` and no other feature flags.
    @Test("hasLinks+hasAttachments round-trips and sets correct bits 12–23")
    func featureFlagsHasLinksHasAttachments() async throws {
        let estate = try await makeEstate()
        let flags: DrawerFeatureFlags = [.hasLinks, .hasAttachments]
        let drawer = try await estate.capture(drawerFrameWithFlags(
            content: "linked drawer", flags: flags), now: Date(timeIntervalSince1970: 1_700_000_000))
        let loaded = try #require(try await estate._peekDrawer(id: drawer.id))
        // hasLinks = 1<<15 = 0x8000, hasAttachments = 1<<12 = 0x1000
        let expectedBits: Int64 = (1 << 15) | (1 << 12)
        #expect(loaded.operationalBitmap & 0xFFF000 == expectedBits)
        #expect(loaded.hasFeatureFlag(.hasLinks))
        #expect(loaded.hasFeatureFlag(.hasAttachments))
        #expect(!loaded.hasFeatureFlag(.hasVoice))
        #expect(!loaded.hasFeatureFlag(.hasImage))
        #expect(!loaded.hasFeatureFlag(.isPinned))
    }

    /// A frame's vault-class bit 30 passes the capture seam (`captureMask`)
    /// into the stored row AND the sealed capture event (its `vault_class`
    /// vocabulary slot); a derived bit a frame sets (27, spanIndexed) is
    /// dropped.
    @Test("vault-class bit 30 survives capture into the row and the sealed event; derived bits do not")
    func captureKeepsVaultClass() async throws {
        let estate = try await makeEstate()
        let flags = DrawerFeatureFlags(rawValue: DrawerFeatureFlags.isVaultClass.rawValue
            | DrawerFeatureFlags.hasLinks.rawValue | DrawerFeatureFlags.spanIndexed.rawValue)
        let drawer = try await estate.capture(drawerFrameWithFlags(content: "vault note", flags: flags), now: Date(timeIntervalSince1970: 1_700_000_000))
        let loaded = try #require(try await estate._peekDrawer(id: drawer.id))
        #expect(loaded.isVaultClass)
        #expect(!loaded.isSpanIndexed, "a frame never sets a derived bit")
        #expect(loaded.operationalBitmap & DrawerFeatureFlags.isLockedZone.rawValue == 0)
        let events = try await estate.store.auditEventsForRow(try #require(UUID(uuidString: drawer.id)))
        let capture = try #require(events.first)
        #expect(capture.afterBitmaps.operational & DrawerFeatureFlags.isVaultClass.rawValue != 0,
                "the sealed capture event records the vault-class mark")
        #expect(capture.afterBitmaps.operational == loaded.operationalBitmap)
    }

    /// `captureBatch` keeps a frame's vault-class bit 30 through the same
    /// `captureMask`.
    @Test("captureBatch keeps the vault-class bit 30 and drops a derived bit")
    func captureBatchKeepsVaultClass() async throws {
        let estate = try await makeEstate()
        let flags = DrawerFeatureFlags(rawValue: DrawerFeatureFlags.isVaultClass.rawValue
            | DrawerFeatureFlags.factsExtracted.rawValue)
        let drawers = try await estate.captureBatch([drawerFrameWithFlags(content: "batched vault note", flags: flags)], now: Date(timeIntervalSince1970: 1_700_000_000))
        let first = try #require(drawers.first)
        let loaded = try #require(try await estate._peekDrawer(id: first.id))
        #expect(loaded.isVaultClass)
        #expect(!loaded.areFactsExtracted)
    }

    /// The channel/kind bits (0–11) are not disturbed by feature flags.
    @Test("featureFlags do not disturb channel or kind bits")
    func featureFlagsDoNotDisturbChannelKindBits() async throws {
        let estate = try await makeEstate()
        let frame = CaptureFrame(
            content: "test",
            channel: .ocr,      // raw 2 → bits 0–5
            room: "r",
            latticeAnchor: LatticeAnchor(udcCode: "4"),
            addedBy: "a",
            embeddingModelID: "m",
            kind: .code,        // raw 1 → bits 6–11
            featureFlags: [.hasLinks]
        )
        let loaded = try #require(try await estate._peekDrawer(
            id: (try await estate.capture(frame, now: Date(timeIntervalSince1970: 1_700_000_000))).id))
        // channel bits 0–5 = 2 (ocr), kind bits 6–11 = 1 (code)
        #expect(loaded.captureChannel == .ocr)
        #expect(loaded.contentKind == .code)
        #expect(loaded.hasFeatureFlag(.hasLinks))
    }
}
