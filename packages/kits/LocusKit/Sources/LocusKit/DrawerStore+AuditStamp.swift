// DrawerStore+AuditStamp.swift
//
// One HLC stamp drawn from the estate's drawer-store generator, for an
// audit-log append made outside the store's own write paths.
// SUBSTRATETYPES_SPEC I-28 and S-167 item 1 require every stamp in the
// estate audit log to come from this one generator; S-167 item 3 names any
// other generator feeding the log a defect its owner fixes (S-637).

import SubstrateTypes

extension DrawerStore {

    /// Draws one stamp from the estate's drawer-store generator. The draw is
    /// a send: it advances the generator, so successive draws, and draws
    /// interleaved with the store's own write stamps, are strictly ordered.
    /// The generator is monotonic, so a draw with an earlier `nowMillis`
    /// still sorts after every stamp already drawn. SUBSTRATETYPES_SPEC I-28
    /// and S-167 item 1 require every stamp in the estate audit log to come
    /// from this one generator; S-167 item 3 names any other generator
    /// feeding the log a defect its owner fixes (S-637).
    ///
    /// A caller outside LocusKit that appends to the estate audit log stamps
    /// the entry with this; it never builds a second generator or an
    /// `HLC(now, 0, 0)` for an audit entry. A transaction body inside the
    /// store, which cannot touch the actor's generator, awaits this to draw
    /// one tick per write as it reaches it (the expunge sibling walk); a
    /// serializable retry draws fresh ticks, which still sort after every
    /// earlier one.
    ///
    /// - Throws: `LocusKitError.hlcCounterExhausted` when the generator is
    ///   exhausted (its last stamp has no successor). The generator is left
    ///   unchanged and the caller must not append the entry.
    public func drawAuditStamp(nowMillis: Int64) throws -> HLC {
        try hlc.stamp(now: nowMillis)
    }
}
