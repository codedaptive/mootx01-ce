// runFinisherStages.swift
//
// The `mootx01 drain` finisher's run on an `openDrainEstate` estate, shared by
// the integration suite `FinisherWALBoundTests` and the validation suite
// `FinisherWALPeakTests`. Twin of Rust `FinisherEstate`
// (`rust/tests/integration/finisher_estate.rs`).

import Foundation
import PersistenceKit
import PersistenceKitSQLite
import GeniusLocusKit

/// Settles the span-encode duty, sets the duty checkpoint bound to
/// `boundPages`, truncates the estate and queue logs (closing a bulk-write
/// bracket runs wal_checkpoint(TRUNCATE)), calls `afterPreStep`, then runs the
/// finisher's heavy stages in its order: a full container-centroid rebuild, the
/// chest re-bin, the anomaly sweep and the basis retrain. Returns the units
/// each of the last three paid.
public func runFinisherStages(_ kit: GeniusLocusKit, _ handle: EstateHandle, root: URL, boundPages: Int, now: Date,
                              afterPreStep: () throws -> Void) async throws -> [DutyKind: Int] {
    while true {
        _ = try await kit.enqueueDuty(.spanEncode, in: handle, now: now)
        let report = try await kit.drainDuty(.spanEncode, in: handle, now: now)
        if report.remainingDebt == 0 || report.unitsPaid == 0 { break }
    }
    await kit.setDutyCheckpointWALPages(boundPages)
    for db in [root.appendingPathComponent("estate.sqlite"), root.appendingPathComponent("estate.queue.sqlite")] {
        let side = try SQLiteStorage(configuration: EstateConfiguration(estateID: UUID(),
            backend: .sqlite(url: db), encryptionConfig: .plaintext))
        try await side.withBulkWrites {}
        await side.close()
    }
    try afterPreStep()

    _ = try await kit.rebuildAllContainerCentroidLanes(handle, now: now)
    var paid: [DutyKind: Int] = [:]
    for kind in [DutyKind.chestRebin, .anomalySweep] {
        while true {
            _ = try await kit.enqueueDuty(kind, in: handle, now: now)
            let report = try await kit.drainDuty(kind, in: handle, now: now)
            paid[kind, default: 0] += report.unitsPaid
            if report.remainingDebt == 0 || report.unitsPaid == 0 { break }
        }
    }
    _ = try await kit.enqueueRetrainBasis(reason: .censusDebt, in: handle, now: now)
    paid[.retrainBasis] = try await kit.payDutyUntilSettled(.retrainBasis, in: handle, now: now).unitsPaid
    return paid
}
