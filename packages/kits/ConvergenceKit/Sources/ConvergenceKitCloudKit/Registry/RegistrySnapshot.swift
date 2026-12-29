// RegistrySnapshot.swift
//
// One fetch of the slot registry, used by SlotClaimOperation.

import Foundation
import CloudKit
import ConvergenceKit

// MARK: - RegistrySnapshot

/// Carries the SlotTable and the raw CKRecord objects (with their change tags)
/// from a single fetch of the registry. The records are needed for eviction CAS
/// (the existing record's change tag is required for .ifServerRecordUnchanged).
struct RegistrySnapshot: Sendable {
    let table: SlotTable
    let recordsBySlot: [Int: CKRecord]

    /// Delegate `claimSlot` to the underlying `SlotTable`.
    func claimSlot(
        for deviceUUID: UUID,
        preferring slot: Int?,
        now: @Sendable () -> Date
    ) -> ClaimDecision {
        table.claimSlot(for: deviceUUID, preferring: slot, now: now)
    }

    var slots: [DeviceSlot] { table.slots }

    /// Look up the fetched CKRecord (with change tag) for a slot number.
    func fetchedRecord(for slot: Int) -> CKRecord? {
        recordsBySlot[slot]
    }
}
