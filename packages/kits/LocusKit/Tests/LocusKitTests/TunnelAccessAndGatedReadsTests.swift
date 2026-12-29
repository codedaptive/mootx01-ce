// TunnelAccessAndGatedReadsTests.swift
//
// Tunnels follow the access rules, and an unset lineage decodes the same way
// on every read:
// - `addTunnel` and `updateTunnelAdjBitmap` refuse a sensitivity off the four
//   tiers, a trust raw above 6 and secret with public, naming the field and
//   never the value, and write nothing (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE,
//   Receiver, The local tunnel writers);
// - `addTunnel` stores the highest of the caller's tier and its endpoint
//   drawers' tiers in bits 6-11, an off-tier endpoint read up, and refuses a
//   public tunnel to a secret drawer (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE,
//   Receiver, The local tunnel writers); the Rust
//   port files the same tiers;
// - a drawer whose stored lineage is empty decodes to its own row key, so its
//   fingerprint is the same on every read.

import Foundation
import Testing
import PersistenceKit
@testable import LocusKit

@Suite("Tunnel access and gated reads", .scratchDirectory)
struct TunnelAccessAndGatedReadsTests {

    private static let refused: [(Int64, String)] = [
        (8 << 6, "sensitivity"), (50 << 6, "sensitivity"), (7 << 18, "trust"), (63 << 18, "trust"),
        // Secret (48) with public exportability (32): I-22.
        (48 << 6 | 32 << 12, "I-22"),
    ]

    private func tunnel(_ id: String, _ adjective: Int64, source: String? = nil, target: String? = nil) -> Tunnel {
        Tunnel(id: id, sourceWing: "w", sourceRoom: "r", sourceDrawerId: source, targetWing: "w", targetRoom: "r2",
               targetDrawerId: target, label: "references", adjectiveBitmap: adjective, addedBy: "test-agent",
               filedAt: Date(timeIntervalSince1970: 1_790_000_000))
    }

    /// A drawer captured at `sensitivity`.
    private func drawer(_ estate: Estate, _ sensitivity: AdjectiveSensitivity) async throws -> String {
        try await estate.capture(CaptureFrame(content: "drawer at tier \(sensitivity.rawValue)", channel: .typed,
            room: "tiers", latticeAnchor: LatticeAnchor(udcCode: "004"), addedBy: "test-agent",
            embeddingModelID: "minilm-v6", sensitivity: sensitivity), now: Date(timeIntervalSince1970: 1_700_000_000)).id
    }

    private func expectRefused(_ adjective: Int64, _ field: String, _ body: () async throws -> Void) async {
        do {
            try await body()
            Issue.record("\(adjective): admitted")
        } catch LocusKitError.invalidContent(let detail) {
            #expect(detail.contains("adjectiveBitmap") && detail.contains(field), "\(adjective): names the field")
            #expect(!detail.contains("\(adjective)") && !detail.contains("\((adjective >> 6) & 63)"),
                    "\(adjective): names no value")
        } catch {
            Issue.record("\(adjective): \(error)")
        }
    }

    @Test("addTunnel and updateTunnelAdjBitmap refuse an undeclared sensitivity or trust and secret with public, naming the field and never the value, and write nothing; a public tunnel to a secret drawer is refused")
    func theTunnelWritersRefuseBadValues() async throws {
        let url = TestStorage.tempURL()
        let estate = try await Estate.create(storage: TestStorage.sqlite(url), owner: OwnerCredentials(ownerIdentifier: "tunnel-owner"),
            now: TestInstant.now)
        let store = await estate.store
        for (index, (adjective, field)) in Self.refused.enumerated() {
            let id = "refused-\(index)"
            await expectRefused(adjective, field) { try await store.addTunnel(tunnel(id, adjective)) }
            #expect(try await store.getTunnel(id: id) == nil, "\(adjective): nothing written")
        }
        // A public tunnel to a secret drawer: the stamped tier makes the I-22 pair.
        let secret = try await drawer(estate, .secret)
        await expectRefused(32 << 12, "I-22") { try await store.addTunnel(tunnel("public-to-secret", 32 << 12, target: secret)) }
        #expect(try await store.getTunnel(id: "public-to-secret") == nil, "public to secret: nothing written")

        // The consolidation restamp refuses the same values and keeps the stored one.
        try await store.addTunnel(tunnel("restamped", 16 << 6))
        for (adjective, field) in Self.refused {
            await expectRefused(adjective, field) { try await store.updateTunnelAdjBitmap(id: "restamped", adjBitmap: adjective) }
            #expect(try await store.getTunnel(id: "restamped")?.adjectiveBitmap == 16 << 6, "\(adjective): kept")
        }
        try await store.updateTunnelAdjBitmap(id: "restamped", adjBitmap: 32 << 6)
        #expect(try await store.getTunnel(id: "restamped")?.adjectiveBitmap == 32 << 6, "a tier is stamped")
    }

    /// The expected tiers match the Rust port's, so both ports file the same.
    @Test("addTunnel stores the highest of the caller's tier and its endpoint drawers' tiers, an off-tier endpoint read up; a drawer it does not hold adds nothing, and a room-level tunnel keeps its own; every other bit is kept")
    func addTunnelTakesTheEndpointDrawersTier() async throws {
        let url = TestStorage.tempURL()
        let storage = TestStorage.sqlite(url)
        let estate = try await Estate.create(storage: storage, owner: OwnerCredentials(ownerIdentifier: "tunnel-owner"),
            now: TestInstant.now)
        let store = await estate.store
        let elevated = try await drawer(estate, .elevated)
        let restricted = try await drawer(estate, .restricted)
        // Drawers whose bits 6-11 hold off-tier raws, as a corrupt or foreign
        // write would leave them.
        var offTier: [Int64: String] = [:]
        for raw: Int64 in [20, 40] {
            let id = try await drawer(estate, .normal)
            _ = try await storage.rowStore.update(table: "drawers", values: ["adjectiveBitmap": .bitmap(raw << 6)],
                where: .eq(Column(table: "drawers", name: "id"), .text(id)))
            offTier[raw] = id
        }
        // (source, target, caller's bitmap, stored tier)
        let cases: [(String?, String?, Int64, Int64)] = [
            (elevated, restricted, 0, 32),
            // A tunnel marked secret to an elevated drawer stays secret.
            (elevated, nil, 48 << 6, 48),
            // A named drawer that is not held adds nothing; the caller's tier stays.
            (UUID().uuidString, nil, 32 << 6, 32),
            // A room-level tunnel keeps the caller's tier.
            (nil, nil, 32 << 6, 32),
            // An off-tier endpoint is read up: raw 20 is restricted, raw 40 secret.
            (offTier[20], nil, 0, 32),
            (nil, offTier[40], 16 << 6, 48),
            (elevated, offTier[20], 0, 32),
        ]
        for (index, (source, target, adjective, tier)) in cases.enumerated() {
            let id = "tier-\(index)"
            try await store.addTunnel(tunnel(id, adjective | 5 << 18, source: source, target: target))
            let stored = try #require(try await store.getTunnel(id: id)).adjectiveBitmap
            #expect(stored >> 6 & 63 == tier, "case \(index): tier")
            #expect(stored & ~(63 << 6) == 5 << 18, "case \(index): every other bit kept")
        }
    }

    @Test("a drawer whose stored lineage is empty decodes to its own row key, and its fingerprint is the same on every read")
    func anEmptyLineageDecodesDeterministically() async throws {
        let url = TestStorage.tempURL()
        let storage = TestStorage.sqlite(url)
        let estate = try await Estate.create(storage: storage, owner: OwnerCredentials(ownerIdentifier: "lineage-owner"),
            now: TestInstant.now)
        let id = try await drawer(estate, .normal)
        _ = try await storage.rowStore.update(table: "drawers", values: ["lineageID": .text("")],
            where: .eq(Column(table: "drawers", name: "id"), .text(id)))
        let store = await estate.store
        let first = try #require(try await store.getDrawer(id: id))
        let second = try #require(try await store.getDrawer(id: id))
        #expect(first.lineageID == second.lineageID, "the same lineage on both reads")
        #expect(first.lineageID == RowKeyDerivation.deterministicRowKey(from: id), "the drawer's own row key")
        // Hex letters in the estate UUID, hashed in the stores' form (`uuidString`).
        let families = EstateFingerprintFamilies(estateUUID: UUID(uuidString: "C0FFEE00-4D2E-4F1A-9B3C-ABCDEF012345")!.uuidString)
        #expect(families.fingerprint(of: first) == families.fingerprint(of: second), "the same fingerprint on both reads")
    }
}
