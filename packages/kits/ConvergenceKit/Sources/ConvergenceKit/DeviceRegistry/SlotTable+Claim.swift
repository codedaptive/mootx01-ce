// SlotTable+Claim.swift
//
// SlotTable.claimSlot(for:preferring:now:): the slot claim decision.

import Foundation

extension SlotTable {

    // ─────────────────────────────────────────────────────────────────────────
    // MARK: - Claim decision
    // ─────────────────────────────────────────────────────────────────────────

    /// Determine the best slot claim action for `deviceUUID`.
    ///
    /// Decision priority (first matching rule wins):
    /// 1. If `preferring` is already owned by this device → `.alreadyOwned(slot)`
    /// 2. Lowest-numbered slot already owned by this device → `.alreadyOwned(slot)`
    /// 3. If `preferring` is free → `.freeSlot(preferring)`
    /// 4. Lowest-numbered free slot → `.freeSlot(n)`
    /// 5. Best ghost-fast-path eviction candidate → `.evictionCandidate(slot)`
    /// 6. Best long-inactivity eviction candidate → `.evictionCandidate(slot)`
    /// 7. No eligible candidate → `.exhausted`
    ///
    /// - Parameters:
    ///   - deviceUUID: The UUID of the device requesting a slot.
    ///   - preferring: Optional preferred slot (the caller's provisionally
    ///     persisted slot, if any). Honoured when already owned or free;
    ///     ignored when another device owns it.
    ///   - now: Injected clock. Must not call `Date()` — callers supply the
    ///     current time so tests can reproduce any scenario deterministically.
    public func claimSlot(
        for deviceUUID: UUID,
        preferring preferredSlot: Int?,
        now: @Sendable () -> Date
    ) -> ClaimDecision {
        let currentTime = now()

        // A stable device identity survives relaunch, so its own claim must be
        // reused before any allocation, including when the registry is full.
        // Skipping this check would consume a fresh slot on every enable.
        if let preferred = preferredSlot,
           let owned = slots.first(where: {
               $0.slot == preferred && $0.deviceUUID == deviceUUID
           }) {
            return .alreadyOwned(owned)
        }
        if let owned = slots
            .filter({ $0.deviceUUID == deviceUUID })
            .min(by: { $0.slot < $1.slot }) {
            return .alreadyOwned(owned)
        }

        let occupiedSlotNumbers = Set(slots.map { $0.slot })
        let allSlotNumbers = Set(1...15)
        let freeSlotNumbers = allSlotNumbers.subtracting(occupiedSlotNumbers)

        // Fast path: preferred slot is free
        if let preferred = preferredSlot, freeSlotNumbers.contains(preferred) {
            return .freeSlot(preferred)
        }

        // Any free slot (lowest numbered for deterministic selection)
        if let lowest = freeSlotNumbers.sorted().first {
            return .freeSlot(lowest)
        }

        // All slots occupied — look for an eviction candidate
        if let candidate = evictionCandidate(now: currentTime) {
            return .evictionCandidate(candidate)
        }

        return .exhausted
    }
}
