// Estate+AuditStamp.swift
//
// One HLC stamp drawn through the estate from its drawer-store generator,
// for an audit-log append made outside LocusKit. `Estate.store` is internal,
// so a caller outside LocusKit that holds only the `Estate` cannot reach its
// `DrawerStore`; the estate passes the draw through. SUBSTRATETYPES_SPEC I-28 and S-167
// item 1 require every stamp in the estate audit log to come from this one
// generator (S-637).

import SubstrateTypes

public extension Estate {

    /// Draws one stamp from the estate's drawer-store generator, by awaiting
    /// `DrawerStore.drawAuditStamp(nowMillis:)`. The draw advances that
    /// generator, so it sorts after every stamp the store has already drawn,
    /// its own write stamps included. An exhausted generator throws
    /// `LocusKitError.hlcCounterExhausted` (R-295) and no stamp is drawn.
    ///
    /// A caller outside LocusKit that appends to the estate audit log stamps
    /// the entry with this; it never builds a second generator.
    func drawAuditStamp(nowMillis: Int64) async throws -> HLC {
        try await store.drawAuditStamp(nowMillis: nowMillis)
    }
}
