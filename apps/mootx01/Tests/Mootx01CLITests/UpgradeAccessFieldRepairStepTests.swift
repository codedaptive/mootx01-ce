// UpgradeAccessFieldRepairStepTests.swift
//
// The upgrade's access-field and fingerprint transcript rendering, including
// its no-work lines, over counts from a scratch SQLite fixture.

import Foundation
import Testing
import LocusKit
import LocusKitSchemaMigrations
import Mootx01TestSupport
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitSchemaMigrations
@testable import mootx01

@Suite("Upgrade access-field repair step")
struct UpgradeAccessFieldRepairStepTests {

    private static let factID = "00000000-0000-4000-8000-0000000fe001"
    private static let tunnelID = "access-repair-tunnel"
    private static let i22FactID = "00000000-0000-4000-8000-0000000fe002"
    private static let acceptedFactID = "00000000-0000-4000-8000-0000000fe003"
    private static let acceptedUndeclared: Int64 = Int64(LocusKit.State.accepted.rawValue) | 17 << 6 | 6 << 18

    private struct Fixture {
        let configuration: EstateConfiguration
    }

    /// A fixture estate under `dir`: a captured drawer, a fact and a tunnel,
    /// then written directly, as an estate stored before the gate's legal
    /// values holds them: the drawer at sensitivity raw 8; the fact at 17 with
    /// trust raw 9; the tunnel at 40 with public exportability (32 << 12); a
    /// second fact declared but secret and public (I-22); a second drawer at
    /// sensitivity raw 8 whose lineage does not decode; an accepted fact the
    /// mapping takes into a forbidden combination; a third drawer whose
    /// lineage is unset and whose stored fingerprint is stale; and a fourth
    /// drawer holding a lowercase-hashed fingerprint.
    private func fixture(_ dir: URL) async throws -> Fixture {
        let configuration = EstateConfiguration(estateID: UUID(),
                                                backend: .sqlite(url: dir.appendingPathComponent("estate.db"), busyTimeout: 5.0))
        let storage = try SQLiteStorage(configuration: configuration)
        let estate = try await LocusKit.Estate.create(storage: storage,
                                                      owner: OwnerCredentials(ownerIdentifier: "upgrade-access-repair"),
                                                      now: testNow)
        let source = try await estate.capture(CaptureFrame(content: "Jacke works at Kohler.", channel: .typed,
            room: "fixtures", latticeAnchor: LatticeAnchor(udcCode: "004"), addedBy: "fixture",
            embeddingModelID: "fixture-model"), now: Date(timeIntervalSince1970: 1_790_000_000))
        try await DrawerStore(storage: storage, now: testNow).addKGFact(KGFact(id: Self.factID, subject: "Jacke", predicate: "works at",
            object: "Kohler", sourceDrawerID: source.id, filedAt: Date(timeIntervalSince1970: 1_790_000_000)))
        try await DrawerStore(storage: storage, now: testNow).addKGFact(KGFact(id: Self.i22FactID, subject: "Jacke", predicate: "knows",
            object: "Maya", sourceDrawerID: source.id, filedAt: Date(timeIntervalSince1970: 1_790_000_000)))
        try await DrawerStore(storage: storage, now: testNow).addKGFact(KGFact(id: Self.acceptedFactID, subject: "Lyon", predicate: "is in",
            object: "France", sourceDrawerID: source.id, filedAt: Date(timeIntervalSince1970: 1_790_000_000)))
        let unset = try await estate.capture(CaptureFrame(content: "Lyon is in France.", channel: .typed,
            room: "fixtures", latticeAnchor: LatticeAnchor(udcCode: "004"), addedBy: "fixture",
            embeddingModelID: "fixture-model"), now: Date(timeIntervalSince1970: 1_790_000_000))
        let lower = try await estate.capture(CaptureFrame(content: "Kohler is in Wisconsin.", channel: .typed,
            room: "fixtures", latticeAnchor: LatticeAnchor(udcCode: "004"), addedBy: "fixture",
            embeddingModelID: "fixture-model"), now: Date(timeIntervalSince1970: 1_790_000_000))
        let corrupt = try await estate.capture(CaptureFrame(content: "Maya lives in Lyon.", channel: .typed,
            room: "fixtures", latticeAnchor: LatticeAnchor(udcCode: "004"), addedBy: "fixture",
            embeddingModelID: "fixture-model"), now: Date(timeIntervalSince1970: 1_790_000_000))
        _ = try await storage.rowStore.update(table: "drawers", values: ["lineageID": .text("not-a-uuid")],
            where: .eq(Column(table: "drawers", name: "id"), .text(corrupt.id)))
        try await DrawerStore(storage: storage, now: testNow).addTunnel(Tunnel(id: Self.tunnelID, sourceWing: "w", sourceRoom: "r",
            targetWing: "w", targetRoom: "r2", label: "references", addedBy: "fixture",
            filedAt: Date(timeIntervalSince1970: 1_790_000_000)))
        let drawerBits = try await stored(configuration, "drawers", source.id)
        let corruptBits = try await stored(configuration, "drawers", corrupt.id)
        let undeclared: [(String, String, Int64)] = [
            ("drawers", source.id, (drawerBits & ~(63 << 6)) | 8 << 6),
            ("drawers", corrupt.id, (corruptBits & ~(63 << 6)) | 8 << 6),
            ("kg_facts", Self.i22FactID, 48 << 6 | 32 << 12),
            ("kg_facts", Self.factID, 17 << 6 | 9 << 18),
            ("tunnels", Self.tunnelID, 40 << 6 | 32 << 12),
            ("kg_facts", Self.acceptedFactID, Self.acceptedUndeclared),
        ]
        for (table, id, adjective) in undeclared {
            _ = try await storage.rowStore.update(table: table, values: ["adjectiveBitmap": .bitmap(adjective)],
                where: .eq(Column(table: table, name: "id"), .text(id)))
        }
        try await unsetLineage(storage, unset.id)
        try await lowercaseFingerprint(storage, lower.id)
        await storage.close()
        return Fixture(configuration: configuration)
    }

    /// Writes drawer `id` the fingerprint of the families seeded from the
    /// lowercase estate UUID text, which moves every
    /// block (the lineage block's letter case is pinned by the shared vector
    /// `drawer_fingerprint_v1.json`).
    private func lowercaseFingerprint(_ storage: any Storage, _ id: String) async throws {
        let manifest = try await storage.rowStore.query(table: "manifest",
            where: .eq(Column(table: "manifest", name: "key"), .text("estate_uuid")), orderBy: [], limit: 1, offset: nil).first
        guard case .text(let raw)? = manifest?["value"], let uuid = UUID(uuidString: raw) else {
            Issue.record("no estate uuid"); return
        }
        #expect(uuid.uuidString != uuid.uuidString.lowercased(), "the fixture estate UUID carries hex letters")
        let drawer = try #require(try await DrawerStore(storage: storage, now: testNow).getDrawer(id: id))
        let lowercase = EstateFingerprintFamilies(estateUUID: uuid.uuidString.lowercased()).fingerprint(of: drawer)
        _ = try await storage.rowStore.update(table: "drawers",
            values: ["content_fingerprint": .blob(Data(lowercase.toBytes()))],
            where: .eq(Column(table: "drawers", name: "id"), .text(id)))
    }

    /// Clears drawer `id`'s stored lineage and writes it a stale fingerprint.
    private func unsetLineage(_ storage: any Storage, _ id: String) async throws {
        _ = try await storage.rowStore.update(table: "drawers",
            values: ["lineageID": .text(""), "content_fingerprint": .blob(Data(count: 32))],
            where: .eq(Column(table: "drawers", name: "id"), .text(id)))
    }

    private func stored(_ configuration: EstateConfiguration, _ table: String, _ id: String) async throws -> Int64 {
        let storage = try SQLiteStorage(configuration: configuration)
        try await LocusKitSchema.openCurrent(storage)
        let row = try await storage.rowStore.query(table: table,
            where: .eq(Column(table: table, name: "id"), .text(id)), orderBy: [], limit: 1, offset: nil).first
        await storage.close()
        switch row?["adjectiveBitmap"] {
        case .int(let value)?, .bitmap(let value)?: return value
        default: return -1
        }
    }

    @Test("the repair counts writes and forbidden combinations, the refresh counts stale fingerprints and a second run writes nothing")
    func countsPerTable() async throws {
        let dir = FileManager.default.temporaryDirectory.appendingPathComponent("upgrade-access-counts-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        let f = try await fixture(dir)
        let now = Date(timeIntervalSince1970: 1_800_000_000)
        let storage = try SQLiteStorage(configuration: f.configuration)
        let counts = try await repairLocusKitAccessFields(storage: storage, admission: mintSchemaUpgradeAdmission(), now: now)
        #expect(counts == AccessFieldRepair.Counts(drawers: 2, kgFacts: 3, tunnels: 1, forbiddenCombinations: 1))
        #expect(UpgradeCommand.accessFieldRepairLines(counts) == [
            "  ✓ access-field repair: 2 drawer(s), 3 fact(s) and 1 tunnel(s) written to the next stricter declared, fileable access",
            "  · forbidden combinations: 1 repaired row(s) now fail one (an accepted row above elevated, say) or carry an undeclared state; a row that fails one has its next gated edit refused until its state moves",
        ])
        let refreshed = try await DrawerFingerprintRefresh.backfill(storage: storage)
        #expect(refreshed == 3)
        #expect(UpgradeCommand.fingerprintRefreshLine(refreshed)
                == "  ✓ drawer fingerprints: 3 rewritten to the one the row hashes to")
        let second = try await repairLocusKitAccessFields(storage: storage, admission: mintSchemaUpgradeAdmission(), now: now)
        #expect(second == AccessFieldRepair.Counts())
        #expect(UpgradeCommand.accessFieldRepairLines(second) == [
            "  ✓ access fields: every sensitivity and trust value is declared, none secret and public",
        ])
        #expect(try await DrawerFingerprintRefresh.backfill(storage: storage) == 0, "a second run writes nothing")
        #expect(UpgradeCommand.fingerprintRefreshLine(0)
                == "  ✓ drawer fingerprints: every stored fingerprint is the one its row hashes to")
        await storage.close()
    }

    @Test("access repair reports per-table and forbidden counts, or no work")
    func accessFieldRepairLinesReportWritesAndForbiddenCombinations() {
        #expect(UpgradeCommand.accessFieldRepairLines(AccessFieldRepair.Counts(drawers: 2, kgFacts: 3, tunnels: 1,
                                                                               forbiddenCombinations: 1)) == [
            "  ✓ access-field repair: 2 drawer(s), 3 fact(s) and 1 tunnel(s) written to the next stricter declared, fileable access",
            "  · forbidden combinations: 1 repaired row(s) now fail one (an accepted row above elevated, say) or carry an undeclared state; a row that fails one has its next gated edit refused until its state moves",
        ])
        #expect(UpgradeCommand.accessFieldRepairLines(AccessFieldRepair.Counts()) == [
            "  ✓ access fields: every sensitivity and trust value is declared, none secret and public",
        ])
    }
}
