// SlotClaimOperation.swift
//
// CloudKit CAS (compare-and-swap) claim flow for the 15-slot device registry.
//
// CLAIM FLOW:
// 1. Fetch all 15 slot records from the manifest's zone in one round-trip.
// 2. Build a DeviceSlot snapshot and run SlotTable.claimSlot() for a decision.
// 3. On .alreadyOwned(existing): return the fetched server claim without a
//    write. On .freeSlot(n): create a new CKRecord for slot n and save with
//    .ifServerRecordUnchanged. A nil change tag means "only insert if absent."
//    On .evictionCandidate(existing): take the fetched record for that slot
//    (which carries the server's change tag), bump the epoch, update all
//    fields, and save with .ifServerRecordUnchanged.
// 4. If the save fails because another device raced to the same slot first
//    (serverRecordChanged error), wait with jittered exponential backoff and
//    retry from step 1.
// 5. If SlotTable returns .exhausted, throw slotExhausted(activeCount:).
// 6. After `maxAttempts` retries all end in CAS failures, throw
//    slotExhausted(activeCount: lastSnapshotCount).
//
// WHY JITTERED BACKOFF:
// Multiple devices evicted simultaneously (e.g. two new devices joining an
// estate with a full registry) race to claim the same eviction candidate.
// Jitter spreads their retries across time so the thundering-herd converges
// rather than ping-ponging in lockstep.
//
// Slot claims use CloudKit compare-and-swap so exactly one device wins.

import Foundation
import CloudKit
import ConvergenceKit
import SubstrateTypes

// MARK: - SlotClaimOperation

/// Performs the CloudKit CAS claim for one device slot.
///
/// Fully injectable: `database`, `rng`, `clock`, and `sleep` are injected so
/// tests can script outcomes, advance time, and skip real network delays.
///
/// Typical usage (inside CloudKitStateActor.enable()):
/// ```swift
/// let op = SlotClaimOperation(
///     database: database,
///     zoneID: zoneID,
///     deviceUUID: identity.deviceUUID,
///     maxAttempts: 8
/// )
/// let claimed = try await op.claim(preferring: identity.slot)
/// ```
public struct SlotClaimOperation: Sendable {

    // MARK: - Configuration

    let database: any CloudKitDatabaseProtocol
    let zoneID: CKRecordZone.ID
    let deviceUUID: UUID

    /// Maximum claim attempts (initial + retries). Bounded to avoid infinite loops
    /// when the registry is persistently contested. On exhaustion throws slotExhausted.
    let maxAttempts: Int

    /// Jitter source: returns a value in [0.0, 1.0). Injected so tests are deterministic.
    let rng: @Sendable () -> Double

    /// Wall-clock source. Injected for deterministic tests.
    let clock: @Sendable () -> Date

    /// Async sleep function. Injected so tests skip real delays.
    let sleep: @Sendable (TimeInterval) async throws -> Void

    // MARK: - Init

    /// Construct a SlotClaimOperation.
    ///
    /// - Parameters:
    ///   - database: The injectable database seam.
    ///   - zoneID: The manifest's sync zone where slot records live.
    ///   - deviceUUID: This device's stable UUID for the slot record's device_uuid field.
    ///   - maxAttempts: Maximum attempts before giving up (default 8).
    ///   - rng: Jitter source returning [0.0, 1.0) (default: Double.random).
    ///   - clock: Current wall-clock source (default: Date()).
    ///   - sleep: Async sleep (default: Task.sleep(for:)).
    public init(
        database: any CloudKitDatabaseProtocol,
        zoneID: CKRecordZone.ID,
        deviceUUID: UUID,
        maxAttempts: Int = 8,
        rng: @Sendable @escaping () -> Double = { Double.random(in: 0.0..<1.0) },
        clock: @Sendable @escaping () -> Date = { Date() },
        sleep: @Sendable @escaping (TimeInterval) async throws -> Void = { interval in
            try await Task.sleep(for: .seconds(interval))
        }
    ) {
        self.database = database
        self.zoneID = zoneID
        self.deviceUUID = deviceUUID
        self.maxAttempts = maxAttempts
        self.rng = rng
        self.clock = clock
        self.sleep = sleep
    }
}
