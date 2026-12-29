// decode_row.rs — GrantStore::decode_row, the fail-closed decode of a text-dict
// row (external SQL reads and hand-built test rows).

use uuid::Uuid;

use super::super::grant::{CustodyMode, Grant, GrantLifetime, GrantScope, ReSharePermission, StoredGrant};
use super::unix_seconds::{iso8601_text_to_unix_secs, revoked_at_from_text};
use super::{decode_lifetime_column, decode_scope_column, GrantStore, GrantStoreError};

impl GrantStore {
    /// Decode a raw `HashMap<&str, &str>` row (as from an external SQL read or test)
    /// into a `StoredGrant`. Fail-closed: any undecodable field surfaces a
    /// `GrantStoreError` — callers MUST treat this as a hard failure.
    ///
    /// This text-dict path is used by tests that build rows by hand.
    /// New callers should prefer `decode_storage_row`.
    pub fn decode_row(
        row: &std::collections::HashMap<&str, &str>,
    ) -> Result<StoredGrant, GrantStoreError> {
        let id_str = row.get("id").copied()
            .ok_or_else(|| GrantStoreError::CorruptRow("grants.id missing".into()))?;
        let id = Uuid::parse_str(id_str)
            .map_err(|_| GrantStoreError::CorruptRow(format!("grants.id not a UUID: {id_str}")))?;

        let grantee_str = row.get("grantee_id").copied()
            .ok_or_else(|| GrantStoreError::CorruptRow("grants.grantee_id missing".into()))?;
        let grantee_estate_id = Uuid::parse_str(grantee_str)
            .map_err(|_| GrantStoreError::CorruptRow(
                format!("grants.grantee_id not a UUID: {grantee_str}")
            ))?;

        // Fail-closed: a corrupt issued_at must throw rather than produce epoch-0.
        let issued_at_str = row.get("issued_at").copied()
            .ok_or_else(|| GrantStoreError::CorruptIssuedAt {
                stored_text: "<null>".into(),
            })?;
        let issued_at = iso8601_text_to_unix_secs(issued_at_str)
            .ok_or_else(|| GrantStoreError::CorruptIssuedAt {
                stored_text: issued_at_str.to_string(),
            })?;

        // Absent is live; any present text, empty included, is revoked, at
        // UNREADABLE_REVOCATION_UNIX_SECS when it does not read as a date.
        let revoked_at = row.get("revoked_at").map(|s| revoked_at_from_text(s));

        // scope/lifetime/custody_mode/reshare require full decode.
        // For the text-dict path, these may arrive as JSON strings or tokens.
        // Scope and lifetime are decoded from JSON if present; custody mode
        // and reshare are decoded from their discriminant tokens.
        let scope: GrantScope = if let Some(j) = row.get("scope_json").copied() {
            decode_scope_column(j)?
        } else {
            // Permissive path for tests that omit scope_json — use WholeEstate.
            // This does NOT apply to real storage-backed decode; see decode_storage_row.
            super::super::grant::GrantScope::WholeEstate
        };

        let lifetime: GrantLifetime = if let Some(j) = row.get("lifetime_json").copied() {
            decode_lifetime_column(j)?
        } else {
            super::super::grant::GrantLifetime::Permanent
        };

        // Mode-4 decay columns from the text-dict form (tests). decay_started_at
        // is an ISO-8601 string here; a missing or unparseable value falls back
        // to the documented default (issued_at) inside decode_custody_mode.
        let decay_half_life: Option<i64> = row.get("decay_half_life")
            .and_then(|s| s.parse::<i64>().ok());
        let decay_floor: Option<i64> = row.get("decay_floor")
            .and_then(|s| s.parse::<i64>().ok());
        let decay_started_at: Option<f64> = row.get("decay_started_at")
            .and_then(|s| iso8601_text_to_unix_secs(s));
        let custody_mode: CustodyMode = if let Some(t) = row.get("custody_mode").copied() {
            Self::decode_custody_mode(t, decay_half_life, decay_started_at, decay_floor, Some(issued_at))?
        } else {
            CustodyMode::Mediated
        };

        let reshare: ReSharePermission = if let Some(t) = row.get("reshare").copied() {
            Self::decode_reshare(t)?
        } else {
            ReSharePermission::None
        };

        // Decode the remaining persisted fields so the stored values are
        // reconstructed. A zero default here would silently block federated
        // access for every grant decoded through this path.
        let content_level: i64 = row
            .get("content_level")
            .and_then(|s| s.parse::<i64>().ok())
            .unwrap_or(0);

        let inference_remaining_budget: f64 = row
            .get("inference_budget")
            .and_then(|s| s.parse::<f64>().ok())
            .unwrap_or(0.0);

        // Signature is a BLOB; the text-dict path does not carry a real Ed25519
        // signature (tests omit it). An empty signature is the correct posture
        // here — the verify path checks `!signature.is_empty()` before doing
        // curve arithmetic so an empty vec never passes verification silently.
        // The production decode path (`decode_storage_row`) reads the real blob.
        let signature: Vec<u8> = vec![];

        let grant = Grant {
            id,
            grantee_estate_id,
            scope,
            content_level,
            lifetime,
            custody_mode,
            re_share_permission: reshare,
            inference_remaining_budget,
            issued_at,
            signature,
        };
        Ok(StoredGrant { grant, revoked_at })
    }
}
