import Foundation
import PersistenceKit

extension GrantStore {
    /// Decode a stored row into a grant plus its revocation instant. Reads no
    /// format stamp, so a pre-1.17 wire form is always
    /// `GrantError.legacyWireForm` here; `decoded` resolves it.
    static func decode(_ row: StorageRow) throws -> StoredGrant {
        func text(_ col: String) throws -> String {
            guard case .text(let s)? = row[col] else {
                throw GrantStoreError.corruptRow("grants.\(col) is not text")
            }
            return s
        }
        guard let id = UUID(uuidString: try text("id")) else {
            throw GrantStoreError.corruptRow("grants.id is not a UUID")
        }
        guard let grantee = UUID(uuidString: try text("grantee_id")) else {
            throw GrantStoreError.corruptRow("grants.grantee_id is not a UUID")
        }
        guard case .blob(let signature)? = row["signature"] else {
            throw GrantStoreError.corruptRow("grants.signature is not a blob")
        }
        // A pre-1.17 form throws `GrantError.legacyWireForm` (fix-it: `mootx01
        // upgrade`, or re-issue on a 1.17 estate, resolved by `decoded`); the
        // grant is refused, never read in the old form.
        let scope = try GrantWireForm.scope(fromColumn: try text("scope_json"))
        let lifetime = try GrantWireForm.lifetime(fromColumn: try text("lifetime_json"))
        // The custody discriminant plus, for mode 4, the persisted decay
        // policy columns. A legacy "physicalDecay" row decodes into timeAging;
        // a row with NULL decay columns gets documented defaults keyed off
        // `issued_at` (see `custodyMode(from:halfLife:startedAt:floor:issuedAt:)`).
        let issuedAtForDecay = Self.date(row["issued_at"])
        let custody = try custodyMode(
            from: try text("custody_mode"),
            halfLife: Self.optionalInt(row["decay_half_life"]),
            startedAt: Self.date(row["decay_started_at"]),
            floor: Self.optionalInt(row["decay_floor"]),
            issuedAt: issuedAtForDecay
        )
        let reshare = try reSharePermission(from: try text("reshare"))
        let contentLevel = Self.int(row["content_level"])
        let budget = Self.double(row["inference_budget"])
        // Fail-closed: a corrupt issued_at must throw rather than fall back
        // to epoch-0. An epoch-0 issue date would silently corrupt lifetime
        // arithmetic: DecayWindow expiry would be computed from 1970, and
        // any caller checking issuedAt against now would receive a fabricated
        // baseline. See GrantStoreError.corruptIssuedAt for full rationale.
        guard let issuedAt = Self.date(row["issued_at"]) else {
            let raw = Self.rawText(row["issued_at"])
            throw GrantStoreError.corruptIssuedAt(storedText: raw)
        }
        let revokedAt = Self.revokedAt(row["revoked_at"])

        let grant = Grant(
            id: id,
            granteeEstateID: grantee,
            scope: scope,
            contentLevel: contentLevel,
            lifetime: lifetime,
            custodyMode: custody,
            reSharePermission: reshare,
            inferenceRemainingBudget: budget,
            issuedAt: issuedAt,
            signature: signature
        )
        return StoredGrant(grant: grant, revokedAt: revokedAt)
    }

    // MARK: - TypedValue extractors

    /// Tolerant integer extraction: a value may arrive as `.int` from
    /// the in-memory backend or as `.int` decoded from SQLite's INTEGER.
    private static func int(_ value: TypedValue?) -> Int {
        switch value {
        case .int(let i): return Int(i)
        case .bitmap(let i): return Int(i)
        default: return 0
        }
    }

    /// Tolerant nullable integer extraction for the optional `decay_*`
    /// columns. Returns `nil` for a NULL/absent column (mode 1–3 rows) and the
    /// integer value otherwise. Distinct from `int(_:)` which floors to `0`;
    /// here `nil` must be preserved so the decay-policy default logic can fire.
    private static func optionalInt(_ value: TypedValue?) -> Int? {
        switch value {
        case .int(let i): return Int(i)
        case .bitmap(let i): return Int(i)
        case .float(let d): return Int(d)
        default: return nil
        }
    }

    private static func double(_ value: TypedValue?) -> Double {
        switch value {
        case .float(let d): return d
        case .int(let i): return Double(i)
        default: return 0
        }
    }

    /// Tolerant date extraction: `.timestamp` from either backend, or
    /// `.text` if a backend hands back the raw ISO-8601 string, read
    /// through PersistenceKit's `ISO8601.date(from:)`. `nil` for NULL, a
    /// missing column, another type, or text that is not ISO-8601; the caller
    /// decides what that means (`issued_at` throws, `decay_started_at`
    /// falls back to `issued_at`). `revoked_at` uses `revokedAt(_:)`.
    private static func date(_ value: TypedValue?) -> Date? {
        switch value {
        case .timestamp(let d): return d
        case .text(let s): return ISO8601.date(from: s)
        default: return nil
        }
    }

    /// The instant an unreadable `revoked_at` reads as:
    /// 0001-01-01T00:00:00.000Z, the PersistenceKit write floor. It precedes
    /// every storable instant, so a grant carrying it is revoked under any
    /// comparison.
    static let unreadableRevocationInstant = Date(timeIntervalSince1970: -62_135_596_800)

    /// The revocation read rule (GENIUSLOCUSKIT_SPEC § grant revocation
    /// read). NULL or a missing column is live (`nil`). Any other value is a
    /// revocation record: its instant when it reads as a date, otherwise
    /// `unreadableRevocationInstant`. A revocation that cannot be read must
    /// never widen access back to a live grant (fail closed).
    private static func revokedAt(_ value: TypedValue?) -> Date? {
        switch value {
        case nil, .null?: return nil
        default: return date(value) ?? unreadableRevocationInstant
        }
    }

    /// Extract the raw text from a TypedValue for error diagnostics.
    /// Returns the string content for `.text` and `.timestamp` variants,
    /// or `"<null>"` when the column is absent or a non-text type.
    private static func rawText(_ value: TypedValue?) -> String {
        switch value {
        case .text(let s): return s
        case .timestamp: return "<non-text timestamp>"
        default: return "<null>"
        }
    }
}
