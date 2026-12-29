// DeviceIdentityStore+ReadWrite.swift
//
// Load, save and load-or-mint of the `_ck_device_identity` row.

import Foundation
import PersistenceKit

extension DeviceIdentityStore {

    // ─────────────────────────────────────────────────────────────────────────
    // MARK: - Read / write
    // ─────────────────────────────────────────────────────────────────────────

    /// Load the persisted identity for this device, or `nil` if none exists.
    public func load() async throws -> DeviceIdentity? {
        let rows = try await storage.rowStore.query(
            table: Self.tableName,
            where: .eq(
                Column(table: Self.tableName, name: "id"),
                .text(Self.selfRowID)
            )
        )
        guard let row = rows.first else { return nil }
        return try Self.decode(row: row.values)
    }

    /// Persist `identity`, replacing any existing row.
    public func save(_ identity: DeviceIdentity) async throws {
        _ = try await storage.rowStore.upsert(
            table: Self.tableName,
            values: [
                "id":          .text(Self.selfRowID),
                "device_uuid": .text(identity.deviceUUID.uuidString),
                "slot":        .int(Int64(identity.slot)),
                "epoch":       .int(identity.epoch),
                // ISO8601 text, per the TEXT date storage invariant.
                "claimed_at":  .text(Self.iso8601.string(from: identity.claimedAt)),
            ],
            conflictColumns: ["id"]
        )
    }

    /// Load the existing identity, or mint and persist a fresh one.
    ///
    /// **Fresh mint:** generates a new stable `deviceUUID`, picks a random
    /// provisional slot (1–15), sets epoch to 1, and persists to the side
    /// table before returning. Subsequent calls return the same stored identity.
    ///
    /// **Idempotency:** if an identity already exists it is returned as-is.
    /// The `now` clock is only used for the `claimedAt` timestamp on a fresh
    /// mint; it is never called on subsequent loads.
    ///
    /// - Parameter now: Injected clock. Never call `Date()` inside this method
    ///   — tests supply a fixed clock for reproducibility.
    public func loadOrMint(now: @Sendable () -> Date) async throws -> DeviceIdentity {
        if let existing = try await load() {
            return existing
        }
        // No persisted identity: mint one. The slot is a random provisional value.
        // A persisted slot can collide with another device's pick. SlotClaimOperation,
        // called right after loadOrMint, confirms or reassigns it via CloudKit CAS.
        let provisional = DeviceIdentity(
            deviceUUID: UUID(),
            slot: Int.random(in: 1...15),
            epoch: 1,
            claimedAt: now()
        )
        try await save(provisional)
        return provisional
    }

    // ─────────────────────────────────────────────────────────────────────────
    // MARK: - Private helpers
    // ─────────────────────────────────────────────────────────────────────────

    private static func decode(row: [String: TypedValue]) throws -> DeviceIdentity {
        guard
            case .text(let uuidStr) = row["device_uuid"],
            let deviceUUID = UUID(uuidString: uuidStr),
            case .int(let slotRaw) = row["slot"],
            case .int(let epoch) = row["epoch"],
            case .text(let claimedAtStr) = row["claimed_at"],
            let claimedAt = iso8601.date(from: claimedAtStr)
        else {
            throw SyncError.decodingFailure(
                detail: "_ck_device_identity row has unexpected column shape"
            )
        }
        return DeviceIdentity(
            deviceUUID: deviceUUID,
            slot: Int(slotRaw),
            epoch: epoch,
            claimedAt: claimedAt
        )
    }
}
