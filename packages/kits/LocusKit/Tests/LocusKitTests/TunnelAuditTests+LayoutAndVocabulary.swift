import Foundation
import IntellectusLib
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit
@testable import SubstrateLib

// Layout and vocabulary, part of TunnelAuditTests.
extension TunnelAuditTests {

    // MARK: - Layout and vocabulary

    @Test("tunnel_layout_and_reserved_insert_refusal", arguments: ["InMemory", "SQLite"])
    func tunnel_layout_and_reserved_insert_refusal(_ backend: String) async throws {
        let h = try await makeHarness(backend)
        // Every declared axis at a non-zero raw: direction 1, lifecycle 1, origin 1, strength 4
        // (bits 9-11), flags 12, 14 and 15, and dreamed provenance (bit 0).
        let layout: Int64 = 1 | (1 << 3) | (1 << 6) | (4 << 9) | (1 << 12) | (1 << 14) | (1 << 15)
        let id = TestStorage.tid("layout")

        let stored = try await h.store.addTunnelAudited(
            tunnel(id, operational: layout, provenance: 1), changedBy: "layout-actor", now: at(100))

        #expect(stored.direction == .bidirectional)
        #expect(stored.lifecycle == .proposed)
        #expect(stored.originClass == .derived)
        #expect(stored.strength == .strong)
        #expect(stored.hasInverse)
        #expect(stored.isEndorsed)
        #expect(stored.isContested)
        #expect(!stored.isRetired)
        #expect(stored.isDreamed)
        #expect(stored.operationalBitmap == layout, "the operational bits store unchanged")

        let undeclared = "Tunnel bitmap contains undeclared fields"
        let gate = "Tunnel capture rejected by gate: "
        let refused: [(label: String, operational: Int64, provenance: Int64, adjective: Int64,
                       expected: String, prefix: Bool)] = [
            ("operational_bit_16", 1 << 16, 0, 0, undeclared, false),
            ("operational_bit_40", 1 << 40, 0, 0, undeclared, false),
            ("direction_raw_4", 4, 0, 0, gate, true),
            ("lifecycle_raw_4", 4 << 3, 0, 0, gate, true),
            ("origin_raw_5", 5 << 6, 0, 0, gate, true),
            ("strength_raw_1", 1 << 9, 0, 0, gate, true),
            ("provenance_bit_1", 0, 1 << 1, 0, undeclared, false),
            ("provenance_bit_20", 0, 1 << 20, 0, undeclared, false),
            ("sensitivity_raw_8", 0, 0, 8 << 6,
             "adjectiveBitmap: the sensitivity field (bits 6-11) is not one of the four tiers", false),
            ("trust_raw_7", 0, 0, 7 << 18,
             "adjectiveBitmap: the trust field (bits 18-23) is not one of the declared trust values", false),
            ("adjective_bit_28", 0, 0, 1 << 28, undeclared, false),
            ("direction_and_operational", 4 | (1 << 16), 0, 0, gate, true),
        ]
        let auditBefore = try await auditCount(h.base)
        for bad in refused {
            let badID = TestStorage.tid("layout-\(bad.label)")
            let refusal = await thrownError {
                _ = try await h.store.addTunnelAudited(
                    tunnel(badID, operational: bad.operational, provenance: bad.provenance, adjective: bad.adjective),
                    changedBy: "layout-actor", now: at(200))
            }
            if let error = refusal as? LocusKitError, case .invalidContent(let message) = error {
                if bad.prefix {
                    #expect(message.hasPrefix(bad.expected), "\(bad.label): \(message)")
                } else {
                    #expect(message == bad.expected, "\(bad.label): \(message)")
                }
            } else {
                Issue.record("\(bad.label): expected invalidContent, got \(String(describing: refusal))")
            }
            #expect(try await h.store.getTunnel(id: badID) == nil, "\(bad.label): no bits are dropped into a row")
        }
        #expect(try await auditCount(h.base) == auditBefore, "no refused layout writes an event")
    }

    @Test("legacy_snapshot_preserved", arguments: ["InMemory", "SQLite"])
    func legacy_snapshot_preserved(_ backend: String) async throws {
        let h = try await makeHarness(backend)
        let id = TestStorage.tid("legacy")
        // A pre-existing row (raw add accepts any operational and provenance bits): retired,
        // direction 1, derived, an undeclared lifecycle raw 5 (bits 3-5), a reserved operational
        // bit 40, a reserved provenance bit 5, a reserved adjective bit 30, and an ext ledger.
        let legacyOperational: Int64 = 1 | (5 << 3) | (1 << 6) | Tunnel.isRetiredBit | (1 << 40)
        let legacyProvenance: Int64 = 1 | (1 << 5)
        let legacyAdjective: Int64 = 1 << 30
        let seeded = tunnel(
            id, operational: legacyOperational, provenance: legacyProvenance,
            adjective: legacyAdjective, ext: "{\"legacy\":true}")
        try await h.store.addTunnel(seeded)
        let rowBefore = try await rawRow(h.base, id)
        let auditBefore = try await auditCount(h.base)

        let out = try await h.store.unretireTunnelAudited(id: id, changedBy: "legacy-actor", now: at(100))

        #expect(legacyOperational ^ out.operationalBitmap == Tunnel.isRetiredBit, "only bit 13 changes")
        #expect(out.operationalBitmap & (1 << 40) != 0, "the reserved operational bit survives")
        #expect((out.operationalBitmap >> 3) & 7 == 5, "the undeclared lifecycle raw 5 is kept, not rebuilt")
        #expect(out.provenanceBitmap == legacyProvenance, "the provenance bits survive")
        #expect(out.adjectiveBitmap == legacyAdjective, "the adjective bits survive")
        #expect(out.ext == "{\"legacy\":true}", "the ext ledger survives")
        let storedAfter = try #require(try await h.store.getTunnel(id: id))
        #expect(legacyOperational ^ storedAfter.operationalBitmap == Tunnel.isRetiredBit,
                "the stored row changes only bit 13")
        let rowAfter = try await rawRow(h.base, id)
        #expect(
            (rowAfter ?? [:]).filter { $0.key != "operationalBitmap" }
                == (rowBefore ?? [:]).filter { $0.key != "operationalBitmap" },
            "every stored column other than the operational bitmap is unchanged")

        let event = try #require(try await auditEvents(h.base, id).first)
        #expect(try await auditCount(h.base) == auditBefore + 1)
        #expect(event.beforeBitmaps?.operational == legacyOperational, "the audit prior is the stored triple")
        #expect((event.beforeBitmaps?.operational ?? 0) ^ event.afterBitmaps.operational == Tunnel.isRetiredBit,
                "the event records only bit 13 changing")
        #expect(event.beforeBitmaps?.provenance == legacyProvenance)
        #expect(event.afterBitmaps.provenance == legacyProvenance)
        #expect(event.afterBitmaps.adjective == legacyAdjective)
    }
}
