@testable import ConvergenceKitCloudKitTestSupport
// SlotFencingScenarios.swift
//
// Slot exhaustion, eviction, and epoch-fencing scenarios.
//
// Six test scenarios for the slot registry's epoch fence. The core invariant is A5 (loud
// failure, not silent): a device with a stale (slot, epoch) is rejected before any data
// record reaches the shared cloud, and is then re-enrolled with a fresh HLC node ID, so its
// reminted entries sort after any pre-eviction write.
//
// COVERAGE:
//   (1) slotExhausted surfaces loudly when all 15 slots are active and non-evictable.
//   (2) Eviction selects the long-inactive slot via a 40-bit masked HLC comparison
//       (the 2026-scale truncation case).
//   (3a) Epoch fence rejects a stale device BEFORE any outbox record reaches the cloud.
//   (3b) remintAll changes nodeID on all entries; reminted HLCs > all pre-eviction HLCs (A2).
//   (3c) Engine auto-reenrolls on push; B converges; cloud records carry new nodeID.
//   (4) Concurrent CAS claimers never share a node ID.
//   (5) LWW ordering is identical on both estates after evict-then-reclaim.
//   (6) Ghost fast-path: old ghost → evictable; recent ghost and heartbeated-active → not.
//
// References:
//   Sources/ConvergenceKit/DeviceRegistry/SlotLongInactivityWindow.swift:28, SlotGhostWindow.swift:23,
//     SlotTable+Eviction.swift:32 — SlotLongInactivityWindow, SlotGhostWindow, evictionCandidate(now:)
//   Sources/ConvergenceKitCloudKit/Registry/EpochFence+Heartbeat.swift:36 — heartbeat: step 3b
//     (epoch check fires before heartbeat save, step 4)
//   Sources/ConvergenceKit/Outbox/OutboxStore.swift:126 — remintAll(from:newNodeID:nowMillis:),
//     which runs the re-mint in OutboxStore+Remint.swift:15
//   FakeCloudKitDatabase.swift — FakeCloudKitDatabase (internal, accessible from same test module)
//   TwoEstateFixture.swift  — two-estate convergence harness
//
// The suite's tests are extensions in SlotFencingScenarios+SlotClaims.swift (1, 4),
// +Eviction.swift (2, 6), +EpochFence.swift (3a, 3b) and +Reenrollment.swift (3c, 5);
// shared helpers are in SlotFencingScenarioSupport.swift and TwoEstateFixture+SlotFencing.swift.

import Testing
import Foundation
import CloudKit
import ConvergenceKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
@testable import ConvergenceKitCloudKit

// ─────────────────────────────────────────────────────────────────────────────
// MARK: - Test suite
// ─────────────────────────────────────────────────────────────────────────────

@Suite("CVK-ICLOUD P4-M3 — Slot exhaustion, eviction, fencing")
struct SlotFencingScenarios {
}
