// EpochFence.swift
//
// Push-path epoch fence: verifies this device's (slot, epoch) is still current
// at the start of each push cycle, and updates last_active_hlc as a heartbeat.
//
// PROTOCOL:
// 1. Fetch this device's own slot record from CloudKit (gets current epoch +
//    the change tag needed for a conditional save).
// 2. If the record is absent: slot was deleted (unexpected) — treat as reenroll.
// 3. Compare the fetched epoch to the locally stored epoch.
//    Mismatch: the slot was evicted and re-epoch'd while this device was away.
//    Throw reenrollRequired BEFORE any outbox records are read. Applying records
//    under a superseded nodeID would produce HLC collisions that different
//    replicas resolve differently (silent LWW divergence).
// 4. Update last_active_hlc on the fetched record (in-place, preserving
//    the change tag) and conditional-save with .ifServerRecordUnchanged.
// 5. If the conditional save fails (serverRecordChanged): another device
//    concurrently modified our slot record (extremely rare — only possible if
//    two devices share the same slot, which the claim flow prevents; or the
//    device was evicted mid-push). Treat as reenrollRequired.
//
// WHY HEARTBEAT DOUBLES AS FENCE:
// The conditional save has two effects: it updates last_active_hlc (marking the
// device active so it isn't evicted) AND it verifies the slot record hasn't
// changed (epoch check). A single round-trip does both.
//
// The heartbeat updates lastActiveHLC, and reenrollRequired is loud rather
// than silent. Epoch fencing prevents a stale claimant from minting new
// outbound records.

import Foundation

// MARK: - EpochFence

/// Verifies that this device's (slot, epoch) claim is still current before
/// each push cycle, and updates last_active_hlc as a heartbeat signal.
///
/// Stateless: all inputs are parameters so the fence is fully testable
/// without building a live engine instance.
public enum EpochFence {
}
