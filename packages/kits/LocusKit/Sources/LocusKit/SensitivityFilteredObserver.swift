// OUTBOUND (S-290): Wraps every StorageObserver.observe() subscription. Events
// with above-ceiling values are suppressed, except keyed UPDATEs become local,
// values-less tombstones. Values-less UPDATEs on the six ceiling-scoped tables
// read all matching base rows by UUID and both text spellings; any above-ceiling
// match produces a tombstone. A read failure withholds the event and logs the
// table and error kind, never row values; a missing row forwards it unchanged.
// Values-less updates outside those tables, or whose non-UUID text id cannot be
// read back from its derived key, can still reach the outbox without values.
// Caller deletes can reach it too (values-less deletes pass; deletes carrying an
// above-ceiling bitmap are suppressed). SQLite update events carry the updated
// row when it can be paired and decoded; the filter uses those values directly.
//
// Tier-rise retraction:
// When a row's tier rises above the ceiling after initial sync (e.g. a "normal"
// drawer promoted to "restricted"), two coordinated changes ship together:
//
// OUTBOUND RETRACTION (SensitivityFilteredObserver.observe, S-290):
// An UPDATE with a row key becomes a synthetic delete (origin: .local, values:
// nil, no HLC or changed columns) if its values, or any stored match on a
// values-less update on the six tables, exceed the current ceiling. A failed
// read withholds the update, not a tombstone; a missing row forwards unchanged.
// recordOutbound enqueues the tombstone and PushCycle sends it to CloudKit;
// peers hard-delete their below-ceiling copies via the normal tombstone path.
//
// WHY the observer is the right seam (not direct outbox injection):
// recordOutbound is the only path that mints HLCs and stamps them onto outbox
// entries in push order. Injecting a synthetic TableChange with origin: .local
// routes through recordOutbound naturally — no HLC generator is needed here, and
// the tombstone competes correctly with any coalesced UPDATE for the same row.
// If the row is demoted back below ceiling before the tombstone is pushed, the
// demotion UPDATE (higher HLC) coalesces over the tombstone in the outbox —
// outbox coalescing (newest HLC wins per (table, row_key)) ensures only the
// UPDATE reaches CloudKit, not the stale tombstone.
//
// WHY synthetic tombstones for UPDATEs only (not INSERT or DELETE):
// - INSERT: above-ceiling content is suppressed, not retracted.
// - DELETE: a values-carrying above-ceiling delete is suppressed. A values-less
//   caller delete forwards without a read; the local delete() path is not the
//   inbound deleteSync() preservation guard.
// - UPDATE: peers may hold a prior below-ceiling snapshot. A keyed update whose
//   bitmap is above-ceiling retracts that snapshot; even if no peer held it,
//   the tombstone is harmless. An above-ceiling update without a key is dropped.
//   Values-less updates outside the six tables or with an unreadable derived
//   non-UUID text id forward without values, as does a missing stored row.
//   SQLite update events carry the updated row when it can be paired and decoded, and the
//   filter checks those values directly.

import Foundation
import os
import MootProductIdentity
import PersistenceKit
import SubstrateTypes

private let sensitivityFilterLog = Logger(
    subsystem: MootProductIdentity.Logging.subsystem, category: "LocusKit")

/// Tables whose values-less updates need a stored bitmap read (S-290).
private let sensitivityCeilingTables: Set<String> = [
    "drawers", "tunnels", "kg_facts", "proposals", "associations", "learned_references",
]

// MARK: - SensitivityFilteredObserver

/// Filters outbound events using the event's bitmap, or a base-row read for a
/// values-less update on the six ceiling-scoped tables (S-290). Above-ceiling
/// updates with keys become tombstones; other above-ceiling events are dropped.
/// A failed read withholds the event; a missing row forwards it without values.
///
/// Every drawers output registers for ceiling-lowering fan-out, regardless of its
/// event set. Upstream completion finishes and deregisters that output; consumer
/// termination cancels its upstream task and deregisters it too. Other tables
/// receive no ceiling-lowering retractions. Blob and dirty-chain streams forward.
struct SensitivityFilteredObserver: StorageObserver {
    let base: any StorageObserver
    let rows: any RowStore
    /// Reads the parent's shared ceiling at event time.
    let ceilingGetter: @Sendable () -> AdjectiveSensitivity
    let retractions: SensitivityRetractionHub

    func observe(table: String, events: Set<StorageEvent>) -> AsyncStream<TableChange> {
        let upstream = base.observe(table: table, events: events)
        let retractions = retractions
        return AsyncStream(bufferingPolicy: .unbounded) { continuation in
            let registration = table == "drawers" ? retractions.register(continuation) : nil
            let task = Task {
                for await change in upstream {
                    if let outbound = await filtered(change) {
                        continuation.yield(outbound)
                    }
                }
                if let registration { retractions.remove(registration) }
                // Finish outside the hub's lock: onTermination deregisters too.
                continuation.finish()
            }
            continuation.onTermination = { _ in
                if let registration { retractions.remove(registration) }
                task.cancel()
            }
        }
    }

    private func filtered(_ change: TableChange) async -> TableChange? {
        let above: Bool
        if change.values == nil, change.event == .update,
           let key = change.rowKey, sensitivityCeilingTables.contains(change.table) {
            do {
                // Match both stored spellings through the shared id lookup:
                // either case twin may carry the stricter bitmap.
                let matches = try await rows.query(
                    table: change.table,
                    where: .idEq(Column(table: change.table, name: "id"), key),
                    orderBy: [], limit: nil, offset: nil)
                let ceiling = ceilingGetter()
                above = matches.contains { exceedsCeiling($0.values, ceiling: ceiling) }
            } catch {
                sensitivityFilterLog.error(
                    "Withheld values-less update for table \(change.table, privacy: .public): \(readErrorKind(error), privacy: .public)")
                return nil
            }
        } else {
            above = exceedsCeiling(change.values, ceiling: ceilingGetter())
        }
        guard above else { return change }
        guard change.event == .update, let key = change.rowKey else { return nil }
        return TableChange(table: change.table, event: .delete,
                           rowKey: key, values: nil, origin: .local)
    }

    func observeBlobs() -> AsyncStream<BlobChange> { base.observeBlobs() }
    func observeDirtyChain() -> AsyncStream<DirtyChainEvent> { base.observeDirtyChain() }
}
