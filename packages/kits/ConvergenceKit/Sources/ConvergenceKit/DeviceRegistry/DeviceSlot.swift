// DeviceSlot.swift
//
// Model for a single entry in the shared device slot registry.
//
// The legacy packed HLC layout (CKRecordMapping.packed, spec B-6: 48 physical
// bits | 12 logical | 4 node) gives 16 node values. Slot 0 is reserved: HLCs
// with node 0 come from pre-registry writes, so no registry entry may use it.
// That leaves slots 1–15 for concurrent live machines.
//
// A participating device owns one claimed slot and fence epoch.

import Foundation
import SubstrateTypes

/// One claimed entry in the 15-slot device registry.
///
/// The legacy packed HLC layout gives the node field 4 bits (16 values). Slot 0 is
/// reserved for pre-registry
/// HLCs (see the file header). Assigning slot 0 would make new HLCs ambiguous
/// with those writes, and the resulting LWW divergence could not be detected
/// or repaired afterwards.
public struct DeviceSlot: Sendable, Equatable {

    /// Registry slot number. Always in 1...15.
    ///
    /// Slot 0 is reserved for pre-registry HLCs. No registry entry may use it.
    public let slot: Int

    /// Epoch counter. Bumped every time this slot is evicted and re-claimed.
    ///
    /// A device that returns after eviction compares its stored epoch against
    /// the registry epoch: a mismatch means the slot was re-assigned (the epoch
    /// fence). The device must re-enroll before applying any records.
    public let epoch: Int64

    /// Stable device identity. Minted once per device/estate pair.
    /// Differentiates machines that share the same iCloud account.
    public let deviceUUID: UUID

    /// Most recent HLC timestamp the device sent as a heartbeat.
    ///
    /// `HLC.zero` means the slot was claimed but the device has never
    /// completed a heartbeat: the ghost-slot condition. Ghost slots are eligible
    /// for fast-path eviction after `SlotGhostWindow`, even though they would
    /// not qualify under the long-inactivity window.
    public let lastActiveHLC: HLC

    /// ISO8601 wall-clock timestamp when this slot was first claimed in
    /// its current epoch. Used together with `lastActiveHLC` to detect
    /// ghost slots: a slot is a ghost when `lastActiveHLC == .zero` and
    /// `claimedAt` is older than `SlotGhostWindow`.
    public let claimedAt: Date

    /// Designated initialiser.
    ///
    /// - Precondition: `slot` must be in `1...15`. Slot 0 is reserved for
    ///   pre-registry HLCs (see the file header).
    public init(slot: Int, epoch: Int64, deviceUUID: UUID,
                lastActiveHLC: HLC, claimedAt: Date) {
        precondition(
            (1...15).contains(slot),
            "DeviceSlot.slot must be 1–15; slot 0 is permanently reserved "
            + "for legacy pre-registry HLCs that used nodeID 0."
        )
        self.slot = slot
        self.epoch = epoch
        self.deviceUUID = deviceUUID
        self.lastActiveHLC = lastActiveHLC
        self.claimedAt = claimedAt
    }
}
