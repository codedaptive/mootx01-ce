// DeviceIdentity.swift
//
// The stored value DeviceIdentityStore persists in the `_ck_device_identity`
// side table.

import Foundation

/// This device's persistent sync identity for a given estate.
///
/// Minted once on first `enable()` and persisted across process restarts.
/// The `deviceUUID` differentiates machines that share one iCloud account.
/// The `slot` is the device's HLC node-ID slot (1–15), confirmed via
/// CloudKit CAS against the shared slot registry (SlotClaimOperation).
public struct DeviceIdentity: Sendable, Equatable {

    /// Stable device UUID. Generated once per device/estate pair.
    /// Never changes for this device's relationship to this estate.
    public let deviceUUID: UUID

    /// The registry slot claimed by this device (1–15).
    ///
    /// Confirmed via CloudKit CAS by `SlotClaimOperation` and persisted here.
    /// A persisted slot is passed as `preferredSlot` to the claim operation on
    /// subsequent `enable()` calls, so the device reclaims the same slot if it
    /// is still free — reducing unnecessary slot changes and HLC outbox remints
    /// across process restarts.
    public let slot: Int

    /// Epoch counter matching the registry record for this slot.
    /// Bumped by the evicting device when it performs a CloudKit CAS
    /// to reclaim the slot. A mismatch between the stored epoch and the
    /// registry epoch signals that this device was evicted (reenrollRequired).
    public let epoch: Int64

    /// ISO8601 wall-clock timestamp when this slot was first claimed
    /// in its current epoch. Stored as a `Date` in the model; persisted
    /// as TEXT ISO8601 in the side table (schema invariant).
    public let claimedAt: Date

    /// Public memberwise initializer.
    /// Swift synthesises an `internal` memberwise init for public structs;
    /// an explicit `public init` is required for cross-module construction.
    public init(deviceUUID: UUID, slot: Int, epoch: Int64, claimedAt: Date) {
        self.deviceUUID = deviceUUID
        self.slot = slot
        self.epoch = epoch
        self.claimedAt = claimedAt
    }
}
