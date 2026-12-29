// SensitivityFilteredStorage.swift
//
// LocusKit owns this wrapper: it reads AdjectiveSensitivity and the
// adjectiveBitmap schema semantics, and both the daemon package (apps/mootx01)
// and the app package (apps/Mootx01-App) import LocusKit, so this is the one
// location both can reference.
//
// Consumer-side sensitivity ceiling wrapper for ConvergenceKit sync.
//
// ConvergenceKit is estate-type-free: it has no concept of adjective bitmaps or
// sensitivity tiers, which are LocusKit schema concerns. The wrapper sits in the
// estate layer, between the sync engine and the underlying storage. It gates two
// paths:
//
// Outbound gating and tier-rise retraction: SensitivityFilteredObserver.swift. Inbound gating:
// SensitivityFilteredRowStore.swift and +SyncGate.swift. Dynamic ceiling: SensitivityFilteredStorage+Retraction.swift.
//
// ─────────────────────────────────────────────────────────────────────────────
// Invariant: the wrapper MUST be the EXACT handle passed to
// engine.enable(manifest:storage:). This is not a convenience; it is a structural
// invariant.
//
// Why: AppliedBatch.storage (AppliedBatch.swift:39) hands the integrity hook the
// same handle the engine holds. Hook writes carry origin == .local and flow into
// the outbox (hook-writes-must-ship). If the raw storage is
// passed to enable() instead of the wrapper, integrity-hook repair writes on
// above-ceiling rows carry origin == .local, enter the outbox, and cross the
// CloudKit wire — leaking above-ceiling content through the hook path even though
// the initial change event was filtered. Passing the wrapper as the single handle
// ensures hook-originated events also go through the filtered observer: an
// above-ceiling update with readable values becomes a content-free tombstone.
// Values-less update limits are stated in SensitivityFilteredObserver.swift; they are not a content guarantee.
//
// SyncController.enable(engine:manifest:ceiling:) enforces this invariant by
// constructing SensitivityFilteredStorage internally and passing it to engine.enable().
// No caller of SyncController should bypass this path.
// ─────────────────────────────────────────────────────────────────────────────
//
// SensitivityFilteredStorage is a final class (not a struct) so SyncController can
// hold a stable reference and update the ceiling after construction.
// ─────────────────────────────────────────────────────────────────────────────

import Foundation
import os
import MootProductIdentity
import PersistenceKit
import SubstrateTypes

// MARK: - SensitivityFilteredStorage

/// A Storage wrapper that enforces a sensitivity ceiling on ConvergenceKit sync I/O.
///
/// ## Purpose
///
/// ConvergenceKit is estate-type-free. It has no concept of sensitivity tiers or
/// adjective bitmaps. `SensitivityFilteredStorage` is the consumer-side (MootGateway)
/// enforcement point that keeps ConvergenceKit sensitivity-ignorant while correctly
/// gating sync at the estate layer.
///
/// ## Invariant — this instance MUST be passed to engine.enable()
///
/// See the file header for the rationale. In short: this wrapper
/// must be the EXACT storage handle `engine.enable(manifest:storage:)` receives.
/// SyncController.enable(engine:manifest:ceiling:) constructs and passes this wrapper.
///
/// ## Outbound gating
///
/// Every `observer.observe()` output filters by the current ceiling (S-290).
/// Above-ceiling values are dropped, except keyed updates become values-less,
/// local tombstones. Values-less updates on the six ceiling-scoped tables read
/// every matching base row by UUID and both text spellings; any above-ceiling
/// match becomes a tombstone. Failed reads withhold and log the table and error kind,
/// never row values. Missing rows forward unchanged.
///
/// Values-less updates outside the six tables or whose non-UUID text id cannot
/// be read back from its derived key still reach an outbox without values, as
/// can caller deletes (values-less deletes forward). SQLite update events carry
/// the updated row when it can be paired and decoded; the filter uses those values directly.
///
/// ## Inbound gating
///
/// `rowStore.insertSync()` / `upsertSync()` refuse, on every table and in this order,
/// an `adjectiveBitmap` sent under another letter case, one sent as anything but an
/// int or bitmap, one above the ceiling (`SensitivityCeilingError`), and one no row
/// may hold (a sensitivity off the tiers, a trust above 6, secret with public).
/// PullCycle counts the throw
/// as a conflict and continues. The row is not written locally. An admitted inbound
/// row then meets LocusKit's inbound rules in the `InboundSyncStorage` this wrapper
/// is built over: the masked drawer bits and kg_facts bit 14 are recomputed for
/// this device (`InboundDeviceLocalBits`), a first-time kg_facts row takes the
/// stricter of its sent access and its held source's, a drawer row that re-grades
/// its source re-derives this device's copies of its facts in the same transaction,
/// and an `operationalBitmap` or `adjectiveBitmap` sent as any type other than int
/// or bitmap is refused.
///
/// ## Tier-rise retraction
///
/// A keyed update above the ceiling, judged by its values or a stored-row read,
/// becomes a tombstone (synthetic delete, origin: .local, nil values, no HLC or
/// changed columns). Peers delete their snapshot through the normal path.
/// `SensitivityFilteredRowStore.deleteSync` blocks a reflected tombstone while
/// any matched local row remains above the current ceiling.
///
/// ## Dynamic ceiling
///
/// `retractAndLowerCeiling(to:tables:)` stores the new ceiling FIRST, then scans
/// base rows and fans tombstones out to every live drawers output, regardless of
/// its event set (S-290). Before the first subscription, tombstones are held in
/// order and flushed to it before upstream events. After any subscription has
/// existed, no live recipient means `streamTerminated`. Upstream completion
/// finishes and deregisters its output; consumer termination deregisters it too.
/// The observer and both row-store surfaces read the shared ceiling; a failed
/// scan leaves it lowered and preserves earlier tombstone deliveries.
///
/// ## Which tables are gated
///
/// Drawers, tunnels, kg_facts, proposals, associations and learned_references rows
/// carry an `adjectiveBitmap` column, so all six are ceiling-gated on outbound and on
/// inbound. Diary rows carry none: the bitmap extraction returns nil and those rows
/// pass both the outbound filter and the inbound gate unchanged.
public final class SensitivityFilteredStorage: Storage, @unchecked Sendable {

    let base: InboundSyncStorage

    // OSAllocatedUnfairLock<AdjectiveSensitivity> provides fast, correct concurrent
    // access to the ceiling from Task contexts (observer/rowStore closures) while the
    // retractAndLowerCeiling, called from the SyncController actor, writes it.
    let _ceiling: OSAllocatedUnfairLock<AdjectiveSensitivity>

    // S-290: one lock-protected hub fans out to live drawers outputs. It holds
    // tombstones only until the first subscription, not between sessions.
    let retractions = SensitivityRetractionHub()

    public init(over seam: InboundSyncStorage, ceiling: AdjectiveSensitivity = .elevated) {
        self.base = seam
        self._ceiling = OSAllocatedUnfairLock(initialState: ceiling)
    }

    public convenience init(wrapping base: any Storage, ceiling: AdjectiveSensitivity = .elevated,
                            now: @escaping @Sendable () -> Date) {
        self.init(over: InboundSyncStorage(wrapping: base, now: now), ceiling: ceiling)
    }
}
