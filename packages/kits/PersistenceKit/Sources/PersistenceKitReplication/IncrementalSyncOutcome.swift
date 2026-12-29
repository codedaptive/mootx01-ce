// IncrementalSyncOutcome.swift
//
// Result of one incremental sync cycle (§6).

import Foundation
import PersistenceKit
import SubstrateTypes

// MARK: - IncrementalSyncOutcome

/// The result of one incremental sync cycle: the cursor to persist, plus what
/// the cycle had to do to resolve what it observed.
///
/// The cursor alone cannot carry this. `ReplicationCursor` is the DURABLE
/// watermark a caller stores and passes back on the next run; cycle resolution
/// is a report about a single run and has no meaning once persisted. Keeping
/// them apart also means a caller that only wants the watermark keeps reading
/// `.cursor` and is unaffected by anything here.
///
/// A caller that ignores `unresolvedTables` still cannot lose data silently:
/// the watermark in `cursor` did not advance for an incomplete cycle, so the
/// next run re-reads the same audit range.
public struct IncrementalSyncOutcome: Sendable, Equatable {

    /// The watermark to persist and pass to the next `sync` call.
    ///
    /// For an incomplete cycle this carries the INCOMING watermark unchanged —
    /// see `unresolvedTables`.
    public let cursor: ReplicationCursor

    /// Tables this cycle re-scanned in full because it observed a change it
    /// could not attribute to a row (sorted).
    ///
    /// Non-empty is normal, not an error: every predicate update and delete on
    /// a durable backend arrives without values and lands here. It is reported
    /// because a whole-table re-scan costs O(table), not O(dirty rows), and a
    /// caller watching replication cost needs to see when that happens.
    public let rescannedTables: [String]

    /// Tables carrying a change this cycle could resolve at NO granularity —
    /// the table declares no primary key, so it can be neither named nor
    /// reconciled (sorted).
    ///
    /// Non-empty means the cycle is INCOMPLETE: no audit events were copied and
    /// `cursor.hlcWatermark` is the incoming watermark, unmoved. Row work that
    /// COULD be resolved was still propagated — an unresolvable change withholds
    /// the watermark, it does not veto the rest of the cycle.
    public let unresolvedTables: [String]

    /// Whether every observed change was resolved. False means the audit
    /// watermark deliberately did not advance.
    public var isComplete: Bool { unresolvedTables.isEmpty }

    public init(
        cursor: ReplicationCursor,
        rescannedTables: [String] = [],
        unresolvedTables: [String] = []
    ) {
        self.cursor = cursor
        self.rescannedTables = rescannedTables
        self.unresolvedTables = unresolvedTables
    }
}
