import Foundation
import LocusKit
import PersistenceKit

/// Persistent store for issued grants — the `grants` table per
/// federation disclosure controls.
///
/// One `GrantStore` is built per open estate, backed by that estate's
/// injected `Storage`. The store's declaration owns the `grants` table
/// only; LocusKit's own declaration covers the LocusKit tables.
///
/// Date columns are TEXT (ISO-8601) per the fleet rule: PersistenceKit maps
/// `.timestamp` to TEXT. `now` is always supplied by the caller, never
/// read from the wall clock inside the store, so persistence is
/// deterministic.
public actor GrantStore {

    let storage: any Storage

    /// Errors internal to grant persistence — surfaced only on a
    /// corrupt or externally-mutated row, which cannot arise from this
    /// kit's own writes (mode 3 is gated before any insert).
    ///
    /// Security posture (access-control fail-closed): a grant row that
    /// cannot be decoded MUST surface an error and grant NOTHING. Silent
    /// widening (fabricated epoch-0 issue dates that corrupt lifetime
    /// arithmetic), silent narrowing (dropped rows), or fabricated values
    /// are all prohibited. The caller must receive an error and make an
    /// explicit decision about how to handle the corrupt row — the store
    /// never substitutes a default that could expand or shrink access.
    enum GrantStoreError: Error, Sendable {
        case corruptRow(String)
        /// The `issued_at` column could not be parsed as an ISO-8601 date.
        /// `storedText` is the raw string from the store for diagnosis.
        /// Throwing this error rather than falling back to epoch-0 is
        /// mandatory: an epoch-0 issue date would make lifetime-window
        /// arithmetic incorrect (a `DecayWindow` grant would compute its
        /// expiry from 1970 instead of the actual issue instant, and an
        /// `Until` grant's expiry check would use a fabricated baseline).
        case corruptIssuedAt(storedText: String)
    }

    /// Construct the store, creating the `grants` table when `storage` does not
    /// hold it. For the estate upgrade; an open estate uses `init(existing:)`.
    public init(storage: any Storage) async throws {
        self.storage = storage
        try await storage.open(schema: Self.schemaDeclaration)
    }

    /// Construct the store on an open estate's `storage`. An estate that records
    /// the current composite must already hold the `grants` table, else this
    /// throws `EstateFormatError.migrationRequired`; any other store gets the
    /// table when it is absent (`GeniusLocusKitSchema.openComponent(_:on:)`).
    init(existing storage: any Storage) async throws {
        self.storage = storage
        try await GeniusLocusKitSchema.openComponent(Self.schemaDeclaration, on: storage)
    }

    // MARK: - Schema

    /// The declaration that owns the `grants` table. Its version is one above
    /// LocusKit's, the version estates already record for this kit ID.
    static var schemaDeclaration: SchemaDeclaration {
        SchemaDeclaration(kitID: "GeniusLocusKit.grants", version: LocusKitSchema.version + 1, tables: [grantsTable])
    }

    /// The `grants` table declaration. Date columns are `.timestamp`
    /// (TEXT ISO-8601). `scope` and `lifetime` are stored as JSON text
    /// because they are sum types, in the type-tagged wire form both ports
    /// write (`GrantWireForm`); `custody_mode` and `reshare` store
    /// their discriminant token for queryability.
    ///
    /// The three `decay_*` columns hold the mode-4 (`timeAging`) custody
    /// policy parameters and are NULL for every other mode. They are
    /// persisted explicitly rather than packed into the `custody_mode` token
    /// so the policy is queryable and so a half-life sweep can filter on
    /// `decay_started_at`.
    static let grantsTable = TableDeclaration(
        name: "grants",
        columns: [
            .text("id"),
            .text("grantee_id"),
            .text("scope_json"),
            .int("content_level"),
            .text("custody_mode"),
            .text("lifetime_json"),
            .text("reshare"),
            .float("inference_budget"),
            .timestamp("issued_at"),
            .timestamp("revoked_at", nullable: true),
            .blob("signature"),
            // Mode-4 time-aging decay policy. NULL for modes 1–3.
            .int("decay_half_life", nullable: true),
            .timestamp("decay_started_at", nullable: true),
            .int("decay_floor", nullable: true),
            // Nullable `.json` forward-compat slot for future custody metadata
            // (the federation/encryption track — e.g. mode-3 share-policy
            // descriptors) without a migration. Insert omits it; nothing reads it.
            .json("ext", nullable: true)
        ],
        primaryKey: ["id"]
    )
}
