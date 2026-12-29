// DirtyDrain.swift
//
// One atomic drain of the incremental replication dirty-set (§6).

import Foundation
import PersistenceKit
import SubstrateTypes

// MARK: - DirtyDrain

/// One atomic drain of the dirty-set, at all three resolutions the session
/// tracks. Draining is all-or-nothing: a caller can never take the keys and
/// leave the table-granularity dirt behind, which is what would let a
/// value-less change fall out of the cycle unnoticed.
struct DirtyDrain: Sendable {
    /// Rows the session could name, because their change carried its
    /// primary-key values.
    let keys: [DirtyKey]

    /// Tables carrying at least one change the session could NOT name, but
    /// CAN re-scan. Each is re-read in full and reconciled against the
    /// destination during the sync run.
    let rescanTables: [String]

    /// Tables carrying a change the session can neither name nor re-scan,
    /// because the table declares no primary key and reconciliation has no
    /// column set to compare on. A cycle carrying any of these is INCOMPLETE.
    let unresolvableTables: [String]

    /// True only when the session observed nothing at all. Changes the session
    /// could not key are NOT nothing, and must never collapse into this
    /// signal — that collapse is the whole of the silence.
    var isEmpty: Bool {
        keys.isEmpty && rescanTables.isEmpty && unresolvableTables.isEmpty
    }
}
