import Foundation
import IntellectusLib
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit
@testable import SubstrateLib

// Audited unretire, part of TunnelAuditTests.
extension TunnelAuditTests {

    // MARK: - Unretire

    @Test("unretire_and_audit_commit_together", arguments: ["InMemory", "SQLite"])
    func unretire_and_audit_commit_together(_ backend: String) async throws {
        let h = try await makeHarness(backend)
        let id = TestStorage.tid("unretire-commit")
        let seeded = tunnel(id, operational: (1 << 6) | Tunnel.isRetiredBit)
        try await h.store.addTunnel(seeded)
        let auditBefore = try await auditCount(h.base)

        let out = try await h.store.unretireTunnelAudited(id: id, changedBy: "unretire-actor", now: at(100))

        #expect(!out.isRetired)
        #expect(out.operationalBitmap == seeded.operationalBitmap & ~Tunnel.isRetiredBit,
                "only bit 13 changes")
        #expect(try await h.store.getTunnel(id: id) == out)
        #expect(try await auditCount(h.base) == auditBefore + 1, "one mutate event commits with the bit write")
        let events = try await auditEvents(h.base, id)
        #expect(events.count == 1)
        #expect(events.first?.verb == "mutate")
        #expect(events.first?.actor == "unretire-actor")
        #expect(events.first?.beforeBitmaps?.operational == seeded.operationalBitmap)
        #expect(events.first?.afterBitmaps.operational == out.operationalBitmap)
    }

    @Test("unretire_audit_failure_preserves_row", arguments: ["InMemory", "SQLite"])
    func unretire_audit_failure_preserves_row(_ backend: String) async throws {
        let h = try await makeHarness(backend)
        let id = TestStorage.tid("unretire-audit-refused")
        let seeded = tunnel(id, operational: Tunnel.isRetiredBit)
        try await h.store.addTunnel(seeded)
        h.storage.faults.arm(.audit(rowID: RowKeyDerivation.deterministicRowKey(from: id)))
        let rowBefore = try await rawRow(h.base, id)
        let auditBefore = try await auditCount(h.base)

        let refusal = await thrownError {
            _ = try await h.store.unretireTunnelAudited(id: id, changedBy: "unretire-actor", now: at(100))
        }

        #expect((refusal as? TunnelAuditFault) == .audit, "the refused audit event reaches the caller")
        #expect(try await rawRow(h.base, id) == rowBefore, "the bit-13 write rolls back with the refused event")
        #expect(try await h.store.getTunnel(id: id) == seeded, "the tunnel stays retired")
        #expect(try await auditCount(h.base) == auditBefore, "no audit event survives the refusal")
    }

    @Test("already_clear_is_noop", arguments: ["InMemory", "SQLite"])
    func already_clear_is_noop(_ backend: String) async throws {
        let h = try await makeHarness(backend)
        let clear = TestStorage.tid("already-clear")
        let retired = TestStorage.tid("retry-after-unretire")
        try await h.store.addTunnel(tunnel(clear, operational: 1 << 6))
        try await h.store.addTunnel(tunnel(retired, operational: Tunnel.isRetiredBit))
        let clearBefore = try await rawRow(h.base, clear)
        let auditBefore = try await auditCount(h.base)

        let unchanged = try await h.store.unretireTunnelAudited(id: clear, changedBy: "noop-actor", now: at(100))

        #expect(try await h.store.getTunnel(id: clear) == unchanged, "the unchanged tunnel is returned")
        #expect(try await rawRow(h.base, clear) == clearBefore, "an already-clear tunnel is not written")
        #expect(try await auditCount(h.base) == auditBefore, "an already-clear tunnel emits no event")

        _ = try await h.store.unretireTunnelAudited(id: retired, changedBy: "noop-actor", now: at(200))
        let afterFirst = try await rawRow(h.base, retired)
        let auditAfterFirst = try await auditCount(h.base)

        let retry = try await h.store.unretireTunnelAudited(id: retired, changedBy: "noop-actor", now: at(300))

        #expect(!retry.isRetired)
        #expect(try await rawRow(h.base, retired) == afterFirst, "a retry after success writes nothing")
        #expect(try await auditCount(h.base) == auditAfterFirst, "a retry after success emits no event")
    }

    @Test("missing_and_tombstoned", arguments: ["InMemory", "SQLite"])
    func missing_and_tombstoned(_ backend: String) async throws {
        let h = try await makeHarness(backend)
        let missing = TestStorage.tid("never-filed")
        let dead = TestStorage.tid("tombstoned-retired")
        try await h.store.addTunnel(tunnel(dead, operational: Tunnel.isRetiredBit, tombstonedAt: at(50)))
        let deadBefore = try await rawRow(h.base, dead)
        let auditBefore = try await auditCount(h.base)

        let missingRefusal = await thrownError {
            _ = try await h.store.unretireTunnelAudited(id: missing, changedBy: "gone-actor", now: at(100))
        }
        let deadRefusal = await thrownError {
            _ = try await h.store.unretireTunnelAudited(id: dead, changedBy: "gone-actor", now: at(100))
        }

        #expect((missingRefusal as? LocusKitError) == .tunnelNotFound(id: missing), "a missing tunnel is not found")
        #expect(try await h.store.getTunnel(id: missing) == nil, "unretire files nothing")
        #expect((deadRefusal as? LocusKitError) == .tunnelNotFound(id: dead),
                "a tombstoned tunnel is not found, retired bit or not")
        #expect(try await rawRow(h.base, dead) == deadBefore, "the tombstoned row is unchanged")
        #expect(try await auditCount(h.base) == auditBefore, "neither refusal emits an event")
    }
}
