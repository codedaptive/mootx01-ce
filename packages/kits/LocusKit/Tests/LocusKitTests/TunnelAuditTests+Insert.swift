// TunnelAuditTests+Insert.swift: the audited-insert tests of TunnelAuditTests. One behaviour (the audited tunnel insert:
// what it commits with its audit row, rolls back and refuses), so the file stays whole past 150 lines.

import Foundation
import IntellectusLib
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit
@testable import SubstrateLib

// Audited insert, part of TunnelAuditTests.
extension TunnelAuditTests {

    // MARK: - Insert

    @Test("insert_and_audit_commit_together", arguments: ["InMemory", "SQLite"])
    func insert_and_audit_commit_together(_ backend: String) async throws {
        let h = try await makeHarness(backend)
        let id = TestStorage.tid("insert-commit")
        let auditBefore = try await auditCount(h.base)

        let stored = try await h.store.addTunnelAudited(
            tunnel(id), changedBy: "insert-actor", now: at(100))

        #expect(try await h.store.getTunnel(id: id) == stored, "the row holds exactly the tunnel the call returned")
        #expect(try await auditCount(h.base) == auditBefore + 1, "one audit event commits with the row")
        let events = try await auditEvents(h.base, id)
        #expect(events.count == 1)
        #expect(events.first?.verb == "capture", "the genesis event is a capture")
    }

    @Test("insert_audit_failure_rolls_back", arguments: ["InMemory", "SQLite"])
    func insert_audit_failure_rolls_back(_ backend: String) async throws {
        let id = TestStorage.tid("insert-audit-refused")
        let h = try await makeHarness(backend)
        h.storage.faults.arm(.audit(rowID: RowKeyDerivation.deterministicRowKey(from: id)))
        let rowBefore = try await rawRow(h.base, id)
        let auditBefore = try await auditCount(h.base)

        let refusal = await thrownError {
            _ = try await h.store.addTunnelAudited(tunnel(id), changedBy: "insert-actor", now: at(100))
        }

        #expect((refusal as? TunnelAuditFault) == .audit, "the refused audit event reaches the caller")
        #expect(try await rawRow(h.base, id) == rowBefore, "the tunnel row rolls back byte for byte")
        #expect(try await auditCount(h.base) == auditBefore, "no audit event survives the refusal")
    }

    @Test("row_failure_has_no_audit", arguments: ["InMemory", "SQLite"])
    func row_failure_has_no_audit(_ backend: String) async throws {
        let h = try await makeHarness(backend)
        let inserted = TestStorage.tid("row-refused-insert")
        let retired = TestStorage.tid("row-refused-unretire")
        try await h.store.addTunnel(tunnel(retired, operational: Tunnel.isRetiredBit))
        let retiredBefore = try await rawRow(h.base, retired)
        let auditBefore = try await auditCount(h.base)
        h.storage.faults.arm(.tunnelRows)

        let insertRefusal = await thrownError {
            _ = try await h.store.addTunnelAudited(tunnel(inserted), changedBy: "row-actor", now: at(100))
        }
        #expect((insertRefusal as? TunnelAuditFault) == .rows, "the refused insert reaches the caller")
        #expect(try await rawRow(h.base, inserted) == nil, "no inserted row survives")
        #expect(try await auditEvents(h.base, inserted).isEmpty, "a refused row has no genesis event")

        let unretireRefusal = await thrownError {
            _ = try await h.store.unretireTunnelAudited(id: retired, changedBy: "row-actor", now: at(200))
        }
        #expect((unretireRefusal as? TunnelAuditFault) == .rows, "the refused update reaches the caller")
        #expect(try await rawRow(h.base, retired) == retiredBefore, "the refused update leaves the retired row unchanged")
        #expect(try await auditCount(h.base) == auditBefore, "neither refused write leaves an audit event")
    }

    @Test("duplicate_insert", arguments: ["InMemory", "SQLite"])
    func duplicate_insert(_ backend: String) async throws {
        let h = try await makeHarness(backend)
        let id = TestStorage.tid("duplicate")
        let first = try await h.store.addTunnelAudited(tunnel(id), changedBy: "first-actor", now: at(100))
        let rowBefore = try await rawRow(h.base, id)
        let auditBefore = try await auditCount(h.base)

        let refusal = await thrownError {
            _ = try await h.store.addTunnelAudited(
                tunnel(id, label: "rewritten"), changedBy: "second-actor", now: at(200))
        }

        #expect(isInvalidContent(refusal), "an existing id is refused as invalid content")
        #expect(try await rawRow(h.base, id) == rowBefore, "the first row is not rewritten")
        #expect(try await auditCount(h.base) == auditBefore, "the refused duplicate writes no event")
        #expect(try await h.store.getTunnel(id: id) == first)
    }

    @Test("case_equivalent_identity", arguments: ["InMemory", "SQLite"])
    func case_equivalent_identity(_ backend: String) async throws {
        let h = try await makeHarness(backend)
        let lower = TestStorage.tid("case-equivalent").lowercased()
        let upper = lower.uppercased()
        _ = try await h.store.addTunnelAudited(tunnel(lower), changedBy: "case-actor", now: at(100))
        let rowBefore = try await rawRow(h.base, lower)
        let auditBefore = try await auditCount(h.base)

        let refusal = await thrownError {
            _ = try await h.store.addTunnelAudited(tunnel(upper), changedBy: "case-actor", now: at(200))
        }

        #expect(isInvalidContent(refusal), "the upper-case spelling of a stored UUID is the same identity")
        #expect(try await h.store.allTunnels().count == 1, "the refused spelling writes no second row")
        #expect(try await rawRow(h.base, lower) == rowBefore, "the stored row is unchanged")
        #expect(try await auditCount(h.base) == auditBefore, "the refused spelling writes no event")
    }

    @Test("parent_second_parent_refused", arguments: ["InMemory", "SQLite"])
    func parent_second_parent_refused(_ backend: String) async throws {
        let h = try await makeHarness(backend)
        let first = TestStorage.tid("parent-first")
        let auditBefore = try await auditCount(h.base)
        _ = try await h.store.addTunnelAudited(
            tunnel(first, kind: .parent, sourceDrawerID: h.endpoint.id), changedBy: "parent-actor", now: at(100))
        let second = TestStorage.tid("parent-second")

        let refusal = await thrownError {
            _ = try await h.store.addTunnelAudited(
                tunnel(second, kind: .parent, sourceDrawerID: h.endpoint.id), changedBy: "parent-actor", now: at(200))
        }

        #expect(isInvalidContent(refusal), "a child keeps one parent tunnel")
        #expect(try await h.store.getTunnel(id: second) == nil, "the refused parent writes no row")
        #expect(try await h.store.getTunnel(id: first) != nil, "the first parent is untouched")
        #expect(try await auditCount(h.base) == auditBefore + 1, "only the first parent's event exists")
    }

    @Test("empty_id_and_actor_refused", arguments: ["InMemory", "SQLite"])
    func empty_id_and_actor_refused(_ backend: String) async throws {
        let h = try await makeHarness(backend)
        let retired = TestStorage.tid("empty-retired")
        try await h.store.addTunnel(tunnel(retired, operational: Tunnel.isRetiredBit))
        let retiredBefore = try await rawRow(h.base, retired)
        let auditBefore = try await auditCount(h.base)

        let emptyID = await thrownError {
            _ = try await h.store.addTunnelAudited(tunnel(""), changedBy: "empty-actor", now: at(100))
        }
        let emptyInsertActor = await thrownError {
            _ = try await h.store.addTunnelAudited(
                tunnel(TestStorage.tid("empty-actor-insert")), changedBy: "", now: at(100))
        }
        let emptyUnretireActor = await thrownError {
            _ = try await h.store.unretireTunnelAudited(id: retired, changedBy: "", now: at(200))
        }
        let emptyUnretireID = await thrownError {
            _ = try await h.store.unretireTunnelAudited(id: "", changedBy: "empty-actor", now: at(200))
        }

        #expect(isInvalidContent(emptyID), "an empty id is invalid content")
        #expect(isInvalidContent(emptyInsertActor), "an empty insert actor is invalid content")
        #expect(isInvalidContent(emptyUnretireActor), "an empty unretire actor is invalid content")
        #expect(isInvalidContent(emptyUnretireID), "an empty unretire id is invalid content")
        #expect(try await h.store.allTunnels().count == 1, "only the seeded tunnel exists")
        #expect(try await rawRow(h.base, retired) == retiredBefore, "the seeded row is unchanged")
        #expect(try await auditCount(h.base) == auditBefore, "no refused call writes an event")
    }
}
