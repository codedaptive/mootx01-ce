// SlotTable+Eviction.swift
//
// SlotTable.evictionCandidate(now:): the ghost fast-path and the
// long-inactivity slow-path eviction rules.

import Foundation
import SubstrateTypes

extension SlotTable {

    // ─────────────────────────────────────────────────────────────────────────
    // MARK: - Eviction candidate
    // ─────────────────────────────────────────────────────────────────────────

    /// Find the best eviction candidate given the current time.
    ///
    /// **Ghost fast-path:** A slot whose `lastActiveHLC`
    /// is `HLC.zero` (never heartbeated) AND whose `claimedAt` is older than
    /// `SlotGhostWindow` is a ghost. Ghosts are checked first because they
    /// provide zero benefit — evicting them is always safe and does not punish
    /// a device that actually produced valid HLCs.
    ///
    /// When multiple ghost slots exist, the oldest-by-claimedAt is selected
    /// to be deterministic and to free the stale claims first.
    ///
    /// **Long-inactivity slow-path:** Among non-ghost slots, the slot whose
    /// `lastActiveHLC.physicalTime` is furthest behind wall-clock beyond
    /// `SlotLongInactivityWindow` is the candidate. When multiple qualify,
    /// the one with the smallest (oldest) `lastActiveHLC` is selected.
    ///
    /// Returns `nil` if no slot qualifies under either window.
    public func evictionCandidate(now: Date) -> DeviceSlot? {
        // Ghost fast-path: never heartbeated + past the ghost window
        let ghosts = slots.filter { slot in
            slot.lastActiveHLC == HLC.zero
            && now.timeIntervalSince(slot.claimedAt) > SlotGhostWindow
        }
        if let oldestGhost = ghosts.min(by: { $0.claimedAt < $1.claimedAt }) {
            return oldestGhost
        }

        // Long-inactivity slow-path: oldest lastActiveHLC past the window.
        // Wall-clock is converted to milliseconds to match HLC physicalTime.
        //
        // lastActiveHLC round-trips through HLC.packed, whose physical field is
        // 40 bits (SubstrateTypes layout: node 8b | logical 16b | physical 40b,
        // HLC.swift). This is not the CKRecordMapping.packed layout, which uses
        // physical 48b | logical 12b | node 4b. A full-width 2026 Unix-ms value
        // (~1.75e12) exceeds 2^40 (~1.10e12), so an unpacked physicalTime is
        // truncated. Comparing it against full-width now-millis would make every
        // slot look ~35 years stale, so every non-ghost slot would become
        // eviction-eligible and fenced eviction would silently stop working.
        // The code therefore masks now-millis into the same 40-bit space, so
        // both sides wrap identically. The window comparison is correct except
        // across a 2^40-ms (~35-year) wrap boundary, which the epoch fence
        // tolerates: a mis-evicted ACTIVE device is fenced loudly at its next
        // heartbeat and re-enrolls without data loss (identity re-mint).
        // BOTH sides are masked: a slot's lastActiveHLC may be full-width
        // (constructed directly, as in tests) or already truncated (round-
        // tripped through packed, as real registry records are). Masking both
        // puts the subtraction in one consistent 40-bit space either way.
        let nowMillis = EpochMillis.from(now) & 0xFF_FFFF_FFFF
        let longInactivityMillis = Int64(SlotLongInactivityWindow * 1000)
        let candidates = slots.filter { slot in
            // Exclude zero-HLC slots (ghosts, handled above)
            slot.lastActiveHLC != HLC.zero
            && (nowMillis - (slot.lastActiveHLC.physicalTime & 0xFF_FFFF_FFFF)) > longInactivityMillis
        }
        // Return the slot with the oldest (smallest) lastActiveHLC
        return candidates.min(by: { $0.lastActiveHLC < $1.lastActiveHLC })
    }
}
