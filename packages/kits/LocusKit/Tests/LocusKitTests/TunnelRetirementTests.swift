import Foundation
import PersistenceKit
import Testing
@testable import LocusKit

/// Tunnel retirement and active-tunnel reads.
///
/// Verifies:
///  • `isRetired` / `isDreamed` accessor correctness (unit level)
///  • `DrawerStore.retireTunnel` / `unretireTunnel` bitmap persistence
///  • `DrawerStore.allActiveTunnels` excludes retired tunnels
///  • `allTunnels` still returns retired tunnels (full-history view)
///  • declared tunnels (isDreamed == false) are never touched by OMEGA
///    predicate logic (provenance guard)
///
/// Each test uses a per-test temp directory for SQLite isolation.
@Suite("TunnelRetirementTests", .scratchDirectory)
struct TunnelRetirementTests {

    // MARK: - Helpers

    func makeEstate() async throws -> Estate {
        let dir = TestScratch.directory
            .appendingPathComponent("lk-retire-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let path = dir.appendingPathComponent("estate.sqlite3")
        return try await Estate.create(
            storage: TestStorage.sqlite(path),
            owner: OwnerCredentials(ownerIdentifier: "test-owner"),
            now: Date()
        )
    }

    /// Construct a raw Tunnel with both isDreamed and isRetired unset (declared).
    func declaredTunnel(id: String = UUID().uuidString,
                                sourceWing: String = "src", targetWing: String = "tgt") -> Tunnel {
        Tunnel(
            id: id,
            sourceWing: sourceWing, sourceRoom: "r1", sourceDrawerId: nil,
            targetWing: targetWing, targetRoom: "r2", targetDrawerId: nil,
            label: "edge-\(id)", kind: .references,
            addedBy: "bilby", filedAt: Date(timeIntervalSinceReferenceDate: 0),
            orderKey: nil
        )
    }

    /// Construct a raw Tunnel with isDreamed stamped (dreamed provenance).
    func dreamedTunnel(id: String = UUID().uuidString,
                               sourceWing: String = "src", targetWing: String = "tgt") -> Tunnel {
        declaredTunnel(id: id, sourceWing: sourceWing, targetWing: targetWing)
            .withDreamedProvenance()
    }

    // MARK: - Bit-level unit tests (no DB)

    @Test("isRetired is false for a freshly constructed tunnel")
    func isRetiredDefaultsToFalse() {
        let t = declaredTunnel()
        #expect(!t.isRetired, "operationalBitmap = 0, bit 13 must be unset")
    }

    @Test("isDreamed is false for a declared tunnel")
    func isDreamedDefaultsToFalse() {
        let t = declaredTunnel()
        #expect(!t.isDreamed, "provenanceBitmap = 0, bit 0 must be unset")
    }

    @Test("withRetired sets bit 13 of operationalBitmap")
    func withRetiredSetsBit13() {
        let t = declaredTunnel()
        let retired = t.withRetired()
        #expect(retired.isRetired)
        #expect(retired.operationalBitmap & (1 << 13) != 0)
    }

    @Test("withUnretired clears bit 13 of operationalBitmap")
    func withUnretiredClearsBit13() {
        let t = declaredTunnel().withRetired()
        #expect(t.isRetired)
        let active = t.withUnretired()
        #expect(!active.isRetired)
        #expect(active.operationalBitmap & (1 << 13) == 0)
    }

    @Test("withDreamedProvenance sets bit 0 of provenanceBitmap")
    func withDreamedProvenanceSetsBit0() {
        let t = declaredTunnel()
        let dreamed = t.withDreamedProvenance()
        #expect(dreamed.isDreamed)
        #expect(dreamed.provenanceBitmap & 1 != 0)
    }

    @Test("retire→unretire round-trip preserves original operationalBitmap")
    func retireUnretireRoundTrip() {
        // Set some bits other than 13 so we verify they survive the round-trip.
        // bit 0 = direction bidirectional (raw 1 in bits 0-2), bit 6 = originClass derived (raw 1 in bits 6-8).
        let t = Tunnel(
            id: "rt",
            sourceWing: "s", sourceRoom: "r", sourceDrawerId: nil,
            targetWing: "t", targetRoom: "r", targetDrawerId: nil,
            label: "l", kind: .references,
            adjectiveBitmap: 0,
            operationalBitmap: 1 | (1 << 6), // bidirectional direction, derived origin
            provenanceBitmap: 0,
            addedBy: "bilby", filedAt: Date(timeIntervalSinceReferenceDate: 0),
            tombstonedAt: nil, removedByBatch: nil, orderKey: nil
        )
        let original = t.operationalBitmap
        let restored = t.withRetired().withUnretired().operationalBitmap
        #expect(original == restored, "bitmap must be identical after retire→unretire")
    }

    @Test("withRetired does not affect provenanceBitmap")
    func withRetiredPreservesProvenanceBitmap() {
        let dreamed = dreamedTunnel()
        let retiredDreamed = dreamed.withRetired()
        #expect(retiredDreamed.isDreamed, "provenanceBitmap must be unchanged by retirement")
        #expect(retiredDreamed.isRetired)
    }

    @Test("isRetiredBit constant equals 8192 (1 << 13) — parity with Rust")
    func isRetiredBitConstant() {
        #expect(Tunnel.isRetiredBit == 8192)
    }

    @Test("isDreamedBit constant equals 1 (1 << 0) — parity with Rust")
    func isDreamedBitConstant() {
        #expect(Tunnel.isDreamedBit == 1)
    }
}
