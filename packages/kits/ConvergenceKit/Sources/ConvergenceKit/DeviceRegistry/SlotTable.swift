// SlotTable.swift
//
// Pure decision logic over an immutable [DeviceSlot] snapshot.
//
// This file is the transport-agnostic core of the slot registry protocol.
// It contains no I/O, no CloudKit imports, and no Date() calls. Nothing is
// persisted here; the registry records live in CloudKit. The compare-and-swap
// that claims or evicts slots lives in ConvergenceKitCloudKit/Registry
// (SlotClaimOperation).
//
// All time comparisons use an injected clock (`now: @Sendable () -> Date`)
// so the table is fully testable with deterministic, reproducible inputs.

import Foundation
import SubstrateTypes

// ─────────────────────────────────────────────────────────────────────────────
// MARK: - SlotTable
// ─────────────────────────────────────────────────────────────────────────────

/// Pure decision logic over an immutable snapshot of the 15-slot device
/// registry. Instances are cheap to create (they hold a value copy of the
/// snapshot array) and are not cached — callers re-create them from the
/// current CloudKit-downloaded snapshot on each decision point.
///
/// All time comparisons use the injected `now` clock argument; there is
/// no `Date()` call inside this type, so tests are deterministic without
/// sleep() calls or time mocking.
public struct SlotTable: Sendable {

    /// The registry snapshot. Contains 0–15 `DeviceSlot` entries.
    public let slots: [DeviceSlot]

    public init(slots: [DeviceSlot]) {
        self.slots = slots
    }

    // ─────────────────────────────────────────────────────────────────────────
    // MARK: - Epoch fencing
    // ─────────────────────────────────────────────────────────────────────────

    /// Check whether an existing (slot, epoch) pair is still valid against
    /// the current registry snapshot.
    ///
    /// - If the slot is **absent** from the snapshot: `.current`
    ///   The slot is free in the shared registry, so the device's provisional
    ///   local claim is uncontested. The CloudKit compare-and-swap in
    ///   SlotClaimOperation confirms or rejects it; until then no fencing is possible.
    ///
    /// - If the slot is **present with the same epoch**: `.current`
    ///   The device's claim is still live in the registry.
    ///
    /// - If the slot is **present with a different epoch**: `.superseded`
    ///   Another device evicted this slot (bumping the epoch) while this
    ///   device was away. The caller raises `SyncError.reenrollRequired`
    ///   before applying any inbound records.
    public func verify(slot: Int, epoch: Int64) -> VerifyResult {
        guard let entry = slots.first(where: { $0.slot == slot }) else {
            // Slot not in registry: the provisional local claim is uncontested.
            // The CloudKit compare-and-swap in SlotClaimOperation arbitrates any
            // concurrent claims.
            return .current
        }
        return entry.epoch == epoch ? .current : .superseded
    }
}
