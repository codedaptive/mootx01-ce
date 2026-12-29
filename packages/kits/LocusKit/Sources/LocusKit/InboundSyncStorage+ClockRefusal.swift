// InboundSyncStorage+ClockRefusal.swift
//
// The refusal a stamp drawn outside `DrawerStore` (`EstateClock.estateStamp`:
// the seam's, or a backfill's) throws when the estate clock's HLC counter is
// exhausted (R-295, S-694).

import PersistenceKit
import SubstrateTypes

extension InboundSyncStorage {

    /// The detail of the `StorageError.constraintViolation` thrown when an
    /// `EstateClock.estateStamp` (the seam's, or a backfill's) cannot draw
    /// another stamp because the estate clock's HLC counter is exhausted
    /// (R-295). The draw happens inside the write's transaction, which rolls back, so nothing is
    /// written. The engines log a refused record's table and key only, never
    /// this text.
    public static let clockExhaustedRefusal =
        "R-295: the HLC counter is exhausted: the write is refused with nothing written"

    /// The storage error for a refused `EstateClock.estateStamp` draw; the
    /// only place that builds it. Per S-694 the refusal is a constraint violation
    /// for this milestone, and the Swift CloudKit pull loop counts it as a conflict
    /// and does not retry it. A distinct PersistenceKit variant replaces it in
    /// a later set, and this helper is the one line to change.
    static func clockRefusal() -> StorageError {
        .constraintViolation(detail: clockExhaustedRefusal)
    }
}
