import ConvergenceKit
import FactExtractionKit
import Foundation
import LatticeLib
import LocusKit
import os
import PersistenceKit
import QueueKit
import SubstrateTypes

public extension GeniusLocusKit {
    /// Reconcile bounded received rows after a pull or open. A missing source,
    /// part, fact, canonical row or cited qualification receipt waits; delivery
    /// order never creates a partial accepted pointer. The transport hook may
    /// call this repeatedly.
    ///
    /// Each pass checks at most `limit` result rows after the acceptance
    /// cursor (checkpoint stream `p14-derivation-acceptance`, job `cursor`),
    /// in result-ID order, and moves the cursor to the last row it read,
    /// whatever that row's disposition. A pass that finds no row after the
    /// cursor writes an empty cursor, so the next pass starts again at the
    /// first row: the cursor laps the table. A waiting or refused row is
    /// therefore checked again once per lap, with no expiry, until a lap
    /// accepts it or finds it stale. An accepted row costs a few row reads
    /// to re-check (its result, the active fact-extractor recipe for a fact
    /// result, the source drawer, the work key's acceptance pointer and the
    /// result it names), then `.retained`, with no artifact or
    /// qualification-proof validation. `mootx01 upgrade` moves the cursor
    /// back to the first row (`rewindDerivationAcceptance`).
    ///
    /// Entry checks, in this order (Rust's port checks in the same order):
    /// a quiesced or draining estate throws `GeniusLocusKitError.estateQuiesced`,
    /// whatever the `limit`; then a `limit` outside 1...256 throws
    /// `DerivationStoreError.invalid`; then a stale handle (closed, or never
    /// opened) throws `GeniusLocusKitError.estateNotOpen`. So a stale handle
    /// with a bad limit throws the invalid-limit error.
    func reconcileDerivedArtifacts(_ handle: EstateHandle, limit: Int = 64, now: Date,
                                   policies: DerivationReceiverPolicies) async throws -> DerivationReceiverReport {
        try requireMounted(handle, verb: "reconcileDerivedArtifacts")
        guard (1...256).contains(limit) else { throw DerivationStoreError.invalid("invalid receiver limit") }
        let storage = try openStorage(handle)
        let checkpoints = try await factCheckpoints(handle)
        let stream = Self.derivationAcceptanceStream
        let job = Self.derivationAcceptanceCursor
        let prior = try await checkpoints.read(id: job, stream: stream)
        let after = prior.flatMap { String(data: $0, encoding: .utf8) }.flatMap { $0.isEmpty ? nil : $0 }
        let predicate: StoragePredicate? = after.map {
            .gt(Column(table: "derivation_results", name: "id"), .text($0))
        }
        let rows = try await storage.rowStore.query(table: "derivation_results", where: predicate,
            orderBy: [OrderClause(column: Column(table: "derivation_results", name: "id"), direction: .ascending)],
            limit: limit, offset: nil)
        var report = DerivationReceiverReport()
        for row in rows {
            try Task.checkCancellation()
            guard case let .text(id)? = row["id"] else { report.invalid += 1; continue }
            let disposition: DerivationDisposition
            do { disposition = try await acceptTransferredDerivation(handle, resultID: id, policies: policies, now: now) }
            catch is DecodingError { report.invalid += 1; report.scanned += 1; continue }
            catch DerivationStoreError.invalid { report.invalid += 1; report.scanned += 1; continue }
            report.scanned += 1
            switch disposition {
            case .accepted: report.accepted += 1
            case .waiting: report.waiting += 1
            case .stale: report.stale += 1
            case .refused: report.refused += 1
            case .invalid: report.invalid += 1
            case .retained, .ready: report.retained += 1
            }
        }
        let next = rows.last.flatMap { row -> Data? in
            if case let .text(id)? = row["id"] { return Data(id.utf8) }
            return nil
        }
        let stamp = HLC(physicalTime: EpochMillis.from(now),
                        logicalCount: 0, nodeID: 0)
        _ = try await checkpoints.compareAndSwap(id: job, stream: stream, expected: prior,
            payload: next ?? Data(), stamp: stamp)
        report.restored += try await restoreDanglingAcceptances(handle, storage: storage, checkpoints: checkpoints,
            limit: limit, stamp: stamp, now: now, policies: policies)
        return report
    }

    /// Moves the acceptance cursor back to the first result row, so the next
    /// `reconcileDerivedArtifacts` pass checks every received row again under
    /// the current rules. It rewinds to the start rather than to the first
    /// refused row because no disposition is recorded anywhere; the cursor
    /// holds only the last ID it read. It writes no content and changes no
    /// acceptance: an accepted row is `.retained` when it is checked again.
    /// Idempotent. `mootx01 upgrade` calls it in its derivation step. Returns
    /// whether a cursor was there to remove. A quiesced or draining estate
    /// throws `GeniusLocusKitError.estateQuiesced`; then a stale handle
    /// (closed, or never opened) throws `GeniusLocusKitError.estateNotOpen`,
    /// before any checkpoint store is built for it.
    @discardableResult
    func rewindDerivationAcceptance(_ handle: EstateHandle) async throws -> Bool {
        try requireMounted(handle, verb: "rewindDerivationAcceptance")
        _ = try estate(for: handle)
        return try await factCheckpoints(handle).delete(id: Self.derivationAcceptanceCursor,
                                                         stream: Self.derivationAcceptanceStream)
    }

    /// The acceptance cursor's checkpoint stream and job. Local to this
    /// device; the checkpoint store never syncs.
    private static var derivationAcceptanceStream: StreamID { StreamID(rawValue: "p14-derivation-acceptance") }
    private static var derivationAcceptanceCursor: JobID { JobID(rawValue: "cursor") }

    /// One bounded page of the acceptance-pointer scan, behind its own cursor
    /// (stream `p14-derivation-dangling`): a pointer whose result row is gone
    /// (a discard or retraction that arrived by sync) gets its best surviving
    /// result back (`restoreBestSurvivor`). The cursor wraps to the first
    /// pointer after the last page. Returns how many work keys accept again.
    private func restoreDanglingAcceptances(_ handle: EstateHandle, storage: any Storage,
                                            checkpoints: QueueCheckpointStore, limit: Int, stamp: HLC, now: Date,
                                            policies: DerivationReceiverPolicies) async throws -> Int {
        let stream = StreamID(rawValue: "p14-derivation-dangling")
        let job = JobID(rawValue: "cursor")
        let prior = try await checkpoints.read(id: job, stream: stream)
        let after = prior.flatMap { String(data: $0, encoding: .utf8) }.flatMap { $0.isEmpty ? nil : $0 }
        let page = try await DerivationStore(storage: storage).danglingAcceptances(after: after, limit: limit)
        var restored = 0
        for workKeyDigest in page.dangling {
            try Task.checkCancellation()
            if try await restoreBestSurvivor(handle, storage: storage, workKeyDigest: workKeyDigest,
                                             excluding: nil, policies: policies, now: now) { restored += 1 }
        }
        _ = try await checkpoints.compareAndSwap(id: job, stream: stream, expected: prior,
            payload: page.last.map { Data($0.utf8) } ?? Data(), stamp: stamp)
        return restored
    }
}
