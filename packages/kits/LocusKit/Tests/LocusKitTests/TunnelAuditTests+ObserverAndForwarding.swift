// TunnelAuditTests+ObserverAndForwarding.swift: the observer finish-failure and Estate forwarding tests of TunnelAuditTests.

import Foundation
import IntellectusLib
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit
@testable import SubstrateLib

extension TunnelAuditTests {

    // MARK: - Observer and forwarding

    @Test("observer_finish_failure_rolls_back", arguments: ["InMemory", "SQLite"])
    func observer_finish_failure_rolls_back(_ backend: String) async throws {
        let h = try await makeHarness(backend)
        let log = TunnelAuditFinishLog()
        let installed = await h.store.installSourceMutationObserver(
            backing: h.storage, observer: TunnelAuditObserver(log: log))
        #expect(installed, "the failing observer installs on the store's own storage")

        let added = TestStorage.tid("observer-add")
        let addRefusal = await thrownError {
            _ = try await h.store.addTunnelAudited(tunnel(added), changedBy: "observer-actor", now: at(100))
        }
        #expect((addRefusal as? TunnelAuditFault) == .finish, "the observer's finish failure reaches the caller")
        #expect(try await h.store.getTunnel(id: added) == nil, "the row rolls back with the finish failure")
        #expect(try await auditEvents(h.base, added).isEmpty, "the event rolls back with the finish failure")

        let retired = TestStorage.tid("observer-unretire")
        try await h.store.addTunnel(tunnel(retired, operational: Tunnel.isRetiredBit))
        let rowBefore = try await rawRow(h.base, retired)
        let auditBefore = try await auditCount(h.base)

        let unretireRefusal = await thrownError {
            _ = try await h.store.unretireTunnelAudited(id: retired, changedBy: "observer-actor", now: at(200))
        }
        #expect((unretireRefusal as? TunnelAuditFault) == .finish, "the unretire finish failure reaches the caller")
        #expect(try await rawRow(h.base, retired) == rowBefore, "the bit-13 write rolls back with the finish failure")
        #expect(try await auditCount(h.base) == auditBefore, "the event rolls back with the finish failure")
        #expect(log.finishes == [at(100), at(200)],
                "finish runs once per source transaction and receives that call's explicit now")
    }

    @Test("forwarding", arguments: ["InMemory", "SQLite"])
    func forwarding(_ backend: String) async throws {
        let estate = try await Estate.create(
            storage: makeBase(backend), owner: OwnerCredentials(ownerIdentifier: "forwarding-owner"),
            now: TestInstant.now)
        let added = TestStorage.tid("forward-insert")

        let stored = try await estate.addTunnelAudited(tunnel(added), changedBy: "estate-actor", now: at(100))

        #expect(try await estate.getTunnel(id: added) == stored)
        let addEvents = try await estate.auditEventsForRow(RowKeyDerivation.deterministicRowKey(from: added))
        #expect(addEvents.map(\.verb) == ["capture"], "Estate reaches the audited insert, not the raw one")

        let retired = TestStorage.tid("forward-unretire")
        try await estate.addTunnel(tunnel(retired, operational: Tunnel.isRetiredBit))
        let out = try await estate.unretireTunnelAudited(id: retired, changedBy: "estate-actor", now: at(200))

        #expect(!out.isRetired)
        let mutateEvents = try await estate.auditEventsForRow(RowKeyDerivation.deterministicRowKey(from: retired))
        #expect(mutateEvents.map(\.verb) == ["mutate"], "Estate reaches the audited unretire")

        let refusal = await thrownError {
            _ = try await estate.addTunnelAudited(tunnel(added), changedBy: "estate-actor", now: at(300))
        }
        #expect(isInvalidContent(refusal), "Estate forwards the duplicate refusal")
    }
}
