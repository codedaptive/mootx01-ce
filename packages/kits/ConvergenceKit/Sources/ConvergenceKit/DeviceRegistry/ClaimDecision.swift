// ClaimDecision.swift
//
// The outcome type of SlotTable.claimSlot(for:preferring:now:).

/// The outcome of `SlotTable.claimSlot(for:preferring:now:)`.
public enum ClaimDecision: Sendable, Equatable {
    /// This device already owns a registry slot. The caller must reuse the
    /// fetched server claim without creating, evicting, or rewriting a record.
    case alreadyOwned(DeviceSlot)

    /// A specific slot number (1–15) is free for immediate claim.
    /// The caller should write a CloudKit record for this slot.
    case freeSlot(Int)

    /// All 15 slots are occupied, but this slot is the best eviction candidate.
    /// The caller should CAS the slot record's epoch to `candidate.epoch + 1`
    /// in CloudKit. On success the caller owns the slot at the new epoch.
    /// On CAS failure (another device evicted first), retry claimSlot().
    case evictionCandidate(DeviceSlot)

    /// All 15 slots are occupied and none qualify for eviction under the
    /// current time windows. SlotClaimOperation throws `SyncError.slotExhausted`.
    case exhausted
}
