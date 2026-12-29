// TunnelAuditTests+ObserverDoubles.swift: the observer and telemetry doubles TunnelAuditTests uses (finish log, failing observer and session, metric sink).

import Foundation
import IntellectusLib
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit
@testable import SubstrateLib

/// Records the `now` each finish receives.
final class TunnelAuditFinishLog: @unchecked Sendable {
    private let lock = NSLock()
    private var recorded: [Date] = []

    func record(_ now: Date) {
        lock.lock(); defer { lock.unlock() }
        recorded.append(now)
    }

    var finishes: [Date] {
        lock.lock(); defer { lock.unlock() }
        return recorded
    }
}

/// Observer whose session fails once the transaction body has returned, before commit.
struct TunnelAuditObserver: DrawerSourceMutationObserver {
    let log: TunnelAuditFinishLog

    func makeSession() -> any DrawerSourceMutationSession {
        TunnelAuditSession(log: log)
    }
}

private struct TunnelAuditSession: DrawerSourceMutationSession {
    let log: TunnelAuditFinishLog

    func observe(before: StorageRow?, after: StorageRow?, rows: any RowStore, now: Date) async throws {}

    func finish(rows: any RowStore, now: Date) async throws {
        log.record(now)
        throw TunnelAuditFault.finish
    }
}

/// Records every telemetry sample, so a test reads the tunnel add counts for one estate.
final class TunnelAuditMetricSink: StatsSink, @unchecked Sendable {
    private let lock = NSLock()
    private var samples: [StatSample] = []

    func receive(_ sample: StatSample) {
        lock.lock(); defer { lock.unlock() }
        samples.append(sample)
    }

    /// The timestamp of each `locuskit.tunnel.add_count` sample tagged with this estate.
    func tunnelAddTimestamps(forEstate estateTag: String) -> [Double] {
        lock.lock(); defer { lock.unlock() }
        return samples.compactMap { (sample: StatSample) -> Double? in
            guard case let .metric(name, _, tags, ts) = sample,
                  name == "locuskit.tunnel.add_count", tags["estate"] == estateTag else { return nil }
            return ts
        }
    }
}
