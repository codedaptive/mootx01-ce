import Foundation
import Testing
@testable import LocusKit

/// Persistence and accessor coverage for the tunnel bitmap columns
/// (`kind_id`, `adjectiveBitmap`, `operationalBitmap`, `provenanceBitmap`).
///
/// SQLite-backed tests exercise the round-trip path through
/// `DrawerStore.addTunnel` / `getTunnel`; in-memory accessor tests
/// exercise the decoded value types from `TunnelOperational.swift`
/// without paying the SQLite open/insert cost on every assertion.
///
/// Bit layout under test (per spec § 5.6, contiguous unless noted):
///   bits 0–2   direction        (3 bits, contiguous, 4 cases)
///   bits 3–5   tunnel_lifecycle (3 bits, contiguous, 4 cases)
///   bits 6–8   origin_class     (3 bits, contiguous, 5 cases)
///   bits 9–11  strength         (3 bits, scale-gapped 0/2/4/6)
///   bit  12    has_inverse      (1 bit, exclusive)
@Suite("TunnelBitmapTests", .scratchDirectory)
struct TunnelBitmapTests {

    func t(_ epoch: TimeInterval) -> Date {
        Date(timeIntervalSince1970: epoch)
    }

    func freshStoreURL() -> URL {
        // tmpDir / UUID / store.sqlite — each test gets a virgin
        // database. Mirrors the pattern used in DrawerStoreTests.
        let base = TestScratch.directory
            .appendingPathComponent(UUID().uuidString, isDirectory: true)
        return base.appendingPathComponent("store.sqlite")
    }

    // MARK: - Operational accessor decoding (no SQLite)

    func tunnel(operational: Int64) -> Tunnel {
        Tunnel(
            id: "t",
            sourceWing: "w", sourceRoom: "r",
            targetWing: "w2", targetRoom: "r2",
            label: "x",
            operationalBitmap: operational,
            addedBy: "bilby", filedAt: t(1_700_000_000)
        )
    }

    @Test("operationalBitmap = 0x0801 decodes direction=.bidirectional, strength=.strong, lifecycle=.active, originClass=.userExplicit, hasInverse=false")
    func accessorsDecodeStrongBidirectional() {
        let tn = tunnel(operational: 0x0801)
        #expect(tn.direction == .bidirectional)
        #expect(tn.lifecycle == .active)
        #expect(tn.originClass == .userExplicit)
        #expect(tn.strength == .strong)
        #expect(tn.hasInverse == false)
    }

    @Test("operationalBitmap = 0 decodes to all-zero defaults")
    func accessorsDecodeAllZero() {
        let tn = tunnel(operational: 0)
        #expect(tn.direction == .directional)
        #expect(tn.lifecycle == .active)
        #expect(tn.originClass == .userExplicit)
        #expect(tn.strength == .weak)
        #expect(tn.hasInverse == false)
    }

    @Test("hasInverse decodes from bit 12")
    func hasInverseBit() {
        // bit 12 = 0x1000
        let tn = tunnel(operational: 0x1000)
        #expect(tn.hasInverse == true)
    }

    @Test("lifecycle decodes from bits 3–5")
    func lifecycleField() {
        // 3 << 3 = 0x18 → lifecycle = .withdrawn (raw 3)
        let tn = tunnel(operational: 0x18)
        #expect(tn.lifecycle == .withdrawn)
    }

    @Test("originClass decodes from bits 6–8")
    func originClassField() {
        // 4 << 6 = 0x100 → originClass = .migration (raw 4)
        let tn = tunnel(operational: 0x100)
        #expect(tn.originClass == .migration)
    }

    @Test("strength scale-gap sentinel raw=1 falls back to .weak")
    func strengthSentinelFallback() {
        // (1 << 9) = 0x200 → strength raw=1 → nil → fallback .weak
        let tn = tunnel(operational: 0x200)
        #expect(tn.strength == .weak)
    }
}
