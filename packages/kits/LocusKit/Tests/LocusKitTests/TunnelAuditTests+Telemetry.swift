// TunnelAuditTests+Telemetry.swift: the tunnel add_count telemetry test of TunnelAuditTests.

import Foundation
import IntellectusLib
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit
@testable import SubstrateLib

extension TunnelAuditTests {

    // MARK: - Telemetry

    @Test("telemetry_after_commit", arguments: ["InMemory", "SQLite"])
    func telemetry_after_commit(_ backend: String) async throws {
        try await withIntellectusLock {
            let h = try await makeHarness(backend)
            let retired = TestStorage.tid("telemetry-retired")
            try await h.store.addTunnel(tunnel(retired, operational: Tunnel.isRetiredBit))
            let estateTag = await h.store.estateUuid.uuidString
            let sink = TunnelAuditMetricSink()
            Intellectus.install(sink: sink)
            Intellectus.setEnabled(true)
            defer {
                Intellectus.setEnabled(false)
                Intellectus.install(sink: NoOpSink.shared)
            }

            let filed = at(900)
            let added = TestStorage.tid("telemetry-insert")
            _ = try await h.store.addTunnelAudited(
                tunnel(added, filedAt: filed), changedBy: "telemetry-actor", now: at(900))
            #expect(sink.tunnelAddTimestamps(forEstate: estateTag) == [filed.timeIntervalSince1970],
                    "one add_count after commit, stamped with the stored filedAt")

            _ = try await h.store.unretireTunnelAudited(id: retired, changedBy: "telemetry-actor", now: at(1000))
            #expect(sink.tunnelAddTimestamps(forEstate: estateTag).count == 1, "unretire emits no add_count")

            let refused = TestStorage.tid("telemetry-refused")
            h.storage.faults.arm(.audit(rowID: RowKeyDerivation.deterministicRowKey(from: refused)))
            _ = await thrownError {
                _ = try await h.store.addTunnelAudited(tunnel(refused), changedBy: "telemetry-actor", now: at(1100))
            }
            h.storage.faults.arm(nil)
            #expect(sink.tunnelAddTimestamps(forEstate: estateTag).count == 1,
                    "a rolled-back add emits no add_count")
        }
    }
}
