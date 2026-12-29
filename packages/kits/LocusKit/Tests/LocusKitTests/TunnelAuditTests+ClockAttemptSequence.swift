// TunnelAuditTests+ClockAttemptSequence.swift: the HLC clock attempt sequence test of TunnelAuditTests.

import Foundation
import IntellectusLib
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit
@testable import SubstrateLib

extension TunnelAuditTests {

    // MARK: - Clock attempt sequence

    @Test("clock_attempt_sequence", arguments: ["InMemory", "SQLite"])
    func clock_attempt_sequence(_ backend: String) async throws {
        // Every valid attempt reserves one HLC tick before its source transaction, refused or not.
        // Empty-validation refusals reserve none. Every attempt shares `now`: the first tick
        // has logical count zero, and each subsequent tick increments that count.
        let h = try await makeHarness(backend, hlc: HLCGenerator(nodeID: 7))
        let clear = TestStorage.tid("clock-clear")
        let existing = TestStorage.tid("clock-existing")
        let missing = TestStorage.tid("clock-missing")
        try await h.store.addTunnel(tunnel(clear, operational: 1 << 6))
        try await h.store.addTunnel(tunnel(existing))
        let now = at(100)

        _ = await thrownError {
            _ = try await h.store.addTunnelAudited(tunnel(""), changedBy: "clock-actor", now: now)
        }
        _ = await thrownError {
            _ = try await h.store.addTunnelAudited(tunnel(TestStorage.tid("clock-empty-actor")), changedBy: "", now: now)
        }
        try await assertSubsequentInsert(h, "after-empty-add", logical: 0, now: now)

        _ = try await h.store.unretireTunnelAudited(id: clear, changedBy: "clock-actor", now: now)
        try await assertSubsequentInsert(h, "after-clear-no-op", logical: 2, now: now)

        _ = await thrownError {
            _ = try await h.store.addTunnelAudited(tunnel(existing), changedBy: "clock-actor", now: now)
        }
        try await assertSubsequentInsert(h, "after-duplicate", logical: 4, now: now)

        _ = await thrownError {
            _ = try await h.store.unretireTunnelAudited(id: missing, changedBy: "clock-actor", now: now)
        }
        try await assertSubsequentInsert(h, "after-missing", logical: 6, now: now)

        _ = await thrownError {
            _ = try await h.store.unretireTunnelAudited(id: "", changedBy: "clock-actor", now: now)
        }
        _ = await thrownError {
            _ = try await h.store.unretireTunnelAudited(id: clear, changedBy: "", now: now)
        }
        try await assertSubsequentInsert(h, "after-empty-unretire", logical: 7, now: now)
    }
}
