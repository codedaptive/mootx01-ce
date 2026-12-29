// DeviceIdentityStore.swift
//
// The identity lives in the same PersistenceKit `Storage` as the sync data,
// so one transaction can update the identity and the sync state together.
// The side table is additive-only and does not touch the application schema.
//
// Schema invariants observed (rules/schema-invariants.md):
//   - NO Bool stored columns. Boolean state lives in Int64 bitmaps.
//   - All date columns are TEXT ISO8601, never REAL (unix float).
//
// kitID convention: "ConvergenceKit" (not "ConvergenceKitCloudKit").
//   Device identity is transport-agnostic; the slot registry protocol
//   would apply to any shared relay backend, not only CloudKit. Using
//   the core kitID keeps the table visible to any future backend.
//
// The table is declared in CKSideSchema (CKSideSchema+Declaration.swift, v9). This file keeps
// `ensureSchema(storage:)`, which delegates to `CKSideSchema.ensure`; the read
// and write helpers are in DeviceIdentityStore+ReadWrite.swift, and the stored
// value is DeviceIdentity (DeviceIdentity.swift).

import Foundation
import PersistenceKit

// ─────────────────────────────────────────────────────────────────────────────
// MARK: - DeviceIdentityStore
// ─────────────────────────────────────────────────────────────────────────────

/// Side-table manager for `_ck_device_identity`.
///
/// Usage (from `CloudKitStateActor.enable()`):
/// ```swift
/// try await DeviceIdentityStore.ensureSchema(storage: storage)
/// let store = DeviceIdentityStore(storage: storage)
/// let identity = try await store.loadOrMint(now: { Date() })
/// ```
///
/// All methods are `async throws` — they issue PersistenceKit I/O and
/// must be awaited in an async context.
public struct DeviceIdentityStore: Sendable {

    // Side table name comes from CKSideSchema, so the name has one source of
    // truth (CKSideSchema.swift).
    static let tableName = CKSideSchema.deviceIdentityTable

    // Fixed primary key for the single-row table. This device has exactly
    // one identity per estate; a sentinel constant avoids needing a ROWID
    // or a surrogate counter.
    static let selfRowID = "self"

    // ISO 8601 formatter shared across all encode/decode calls in this type.
    // ISO8601DateFormatter is documented as thread-safe once configured; the
    // `nonisolated(unsafe)` annotation satisfies Swift 6 strict concurrency
    // without disabling the thread-safety guarantee. The formatter is created
    // once at first access and then only read (never mutated) after that.
    nonisolated(unsafe) static let iso8601: ISO8601DateFormatter = {
        let f = ISO8601DateFormatter()
        // .withInternetDateTime produces "yyyy-MM-dd'T'HH:mm:ssZZZZZ",
        // which is human-readable, string-sortable, and unambiguous.
        f.formatOptions = [.withInternetDateTime]
        return f
    }()

    let storage: any Storage

    public init(storage: any Storage) {
        self.storage = storage
    }

    // ─────────────────────────────────────────────────────────────────────────
    // MARK: - Schema
    // ─────────────────────────────────────────────────────────────────────────

    public static func ensureSchema(storage: any Storage) async throws {
        try await CKSideSchema.ensure(storage: storage)
    }
}
