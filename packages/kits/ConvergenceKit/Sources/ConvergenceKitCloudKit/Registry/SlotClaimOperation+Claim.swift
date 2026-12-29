// SlotClaimOperation+Claim.swift
//
// SlotClaimOperation.claim(preferring:): the retrying CAS claim loop.

import Foundation
import MootProductIdentity
import CloudKit
import ConvergenceKit
import SubstrateTypes
import os

private let logger = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "ConvergenceKitCloudKit.SlotClaim")

extension SlotClaimOperation {

    // MARK: - Claim

    /// Claim a registry slot for `deviceUUID`, preferring `preferredSlot` if free.
    ///
    /// The caller supplies a preferred slot (the previously persisted slot, if any)
    /// to preserve the same server claim across process restarts. Any slot
    /// already owned by this stable device UUID is reused before allocation.
    /// Otherwise the lowest free slot is used. If all slots are occupied, an
    /// eviction candidate is chosen per SlotTable logic.
    ///
    /// - Parameter preferredSlot: Optional preferred slot number (1–15), typically
    ///   loaded from DeviceIdentityStore. Reused when this device owns it and
    ///   ignored when another device owns it.
    /// - Returns: The claimed DeviceSlot (slot, epoch, deviceUUID, claimedAt populated;
    ///   lastActiveHLC is HLC.zero — the first heartbeat happens at the start of the
    ///   next push cycle via EpochFence).
    /// - Throws:
    ///   - `SyncError.slotExhausted(activeCount:)` — all 15 slots occupied by
    ///     recently-active devices AND all eviction candidates lost their CAS
    ///     races, or no eviction candidates exist.
    ///   - `SyncError.transportFailure` — CloudKit network error fetching the snapshot.
    public func claim(preferring preferredSlot: Int?) async throws -> DeviceSlot {
        var lastSnapshotCount = 0

        for attempt in 0..<maxAttempts {
            // Backoff before retry (skip on the first attempt).
            if attempt > 0 {
                let base: TimeInterval = 0.1 * pow(2.0, Double(attempt - 1))
                let capped = min(base, 5.0)
                // Jitter: [0.5, 1.0) × capped to reduce thundering-herd.
                let jittered = capped * (0.5 + 0.5 * rng())
                logger.info("slot claim: attempt \(attempt), backoff \(String(format: "%.2f", jittered))s")
                try await sleep(jittered)
            }

            // Step 1: Fetch current registry snapshot (all 15 slot records).
            let snapshot = try await fetchSnapshot()
            lastSnapshotCount = snapshot.slots.count

            // Step 2: Run SlotTable decision logic.
            let now = clock
            let decision = snapshot.claimSlot(
                for: deviceUUID,
                preferring: preferredSlot,
                now: now
            )

            switch decision {

            case .alreadyOwned(let existing):
                // The fetched record is already authoritative for this stable
                // device UUID. Returning it without a write preserves its
                // epoch and heartbeat while avoiding a needless CAS race.
                logger.info("slot claim: reusing owned slot \(existing.slot)")
                return existing

            case .freeSlot(let slotNumber):
                // Step 3a: Create a new slot record and CAS-insert it.
                let newSlot = DeviceSlot(
                    slot: slotNumber,
                    epoch: 1,
                    deviceUUID: deviceUUID,
                    lastActiveHLC: HLC.zero,
                    claimedAt: clock()
                )
                let newRecord = SlotRecordMapping.record(from: newSlot, zoneID: zoneID)
                if try await casModify(record: newRecord) {
                    logger.info("slot claim: claimed free slot \(slotNumber)")
                    return newSlot
                }
                // CAS failed — another device just claimed this slot. Retry.
                logger.info("slot claim: CAS failed on free slot \(slotNumber), retrying")

            case .evictionCandidate(let victim):
                // Step 3b: Evict and re-claim the victim slot.
                // We already have the fetched record (with change tag) from the snapshot.
                guard let victimRecord = snapshot.fetchedRecord(for: victim.slot) else {
                    // Snapshot is inconsistent (SlotTable said evict but record absent).
                    // Retry to get a fresh snapshot.
                    logger.warning("slot claim: eviction candidate \(victim.slot) missing from snapshot, retrying")
                    continue
                }
                let newEpoch = victim.epoch + 1
                let evictedSlot = DeviceSlot(
                    slot: victim.slot,
                    epoch: newEpoch,
                    deviceUUID: deviceUUID,
                    lastActiveHLC: HLC.zero,
                    claimedAt: clock()
                )
                // Populate the fetched record in place — preserves its change tag for CAS.
                SlotRecordMapping.populate(record: victimRecord, from: evictedSlot)
                if try await casModify(record: victimRecord) {
                    logger.info("slot claim: evicted slot \(victim.slot) (epoch \(victim.epoch) → \(newEpoch))")
                    return evictedSlot
                }
                // CAS failed — another device evicted the same slot first. Retry.
                logger.info("slot claim: CAS failed evicting slot \(victim.slot), retrying")

            case .exhausted:
                // All 15 slots occupied, no eligible eviction candidates.
                // This is a real operational event (15 concurrent machines).
                throw SyncError.slotExhausted(activeCount: lastSnapshotCount)
            }
        }

        // Exhausted all retry attempts with no successful claim.
        throw SyncError.slotExhausted(activeCount: lastSnapshotCount)
    }
}
