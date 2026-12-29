// decode_storage_row.rs — GrantStore::decode_storage_row, the fail-closed decode
// of a `RowStore` row into a `StoredGrant`.

use uuid::Uuid;
use persistence_kit::types::{StorageRow, TypedValue};

use super::super::grant::{Grant, StoredGrant};
use super::unix_seconds::{iso8601_text_to_unix_secs, millis_to_unix_secs, revoked_at_from_text};
use super::{decode_lifetime_column, decode_scope_column, GrantStore, GrantStoreError, UNREADABLE_REVOCATION_UNIX_SECS};

impl GrantStore {
    /// Decode a `StorageRow` (as returned by a `RowStore::query` call) into a
    /// `StoredGrant`. Fail-closed: any undecodable required field surfaces a
    /// `GrantStoreError` — callers MUST treat this as a hard failure and MUST
    /// NOT honour the grant.
    ///
    /// Security posture: `issued_at` failures throw `CorruptIssuedAt` rather
    /// than substituting epoch-0. An epoch-0 `issued_at` is a fabricated value
    /// that corrupts lifetime arithmetic. Access-control data must fail-closed.
    ///
    /// Reads no format stamp, so a pre-1.17 wire form is always
    /// `LegacyWireForm` here; the store's reads resolve it (`decode_stored`).
    pub fn decode_storage_row(row: &StorageRow) -> Result<StoredGrant, GrantStoreError> {
        // Helper: extract required text column, fail-closed on missing/wrong type.
        let text = |col: &str| -> Result<String, GrantStoreError> {
            match row.get(col) {
                Some(TypedValue::Text(s)) => Ok(s.clone()),
                Some(other) => Err(GrantStoreError::CorruptRow(
                    format!("grants.{col} expected Text, got {:?}", other.type_description())
                )),
                None => Err(GrantStoreError::CorruptRow(
                    format!("grants.{col} missing")
                )),
            }
        };

        let id = Uuid::parse_str(&text("id")?)
            .map_err(|_| GrantStoreError::CorruptRow("grants.id is not a UUID".into()))?;

        let grantee_id = Uuid::parse_str(&text("grantee_id")?)
            .map_err(|_| GrantStoreError::CorruptRow("grants.grantee_id is not a UUID".into()))?;

        // Fail-closed: a corrupt issued_at must throw rather than produce epoch-0.
        // See GrantStoreError::CorruptIssuedAt for the security rationale.
        let issued_at_unix = match row.get("issued_at") {
            Some(TypedValue::Text(s)) => {
                iso8601_text_to_unix_secs(s).ok_or_else(|| GrantStoreError::CorruptIssuedAt {
                    stored_text: s.clone(),
                })?
            }
            // SQLite and PostgreSQL hand a TIMESTAMP column back as
            // `Timestamp(epoch MILLISECONDS)`; the grant subsystem works in
            // f64 Unix seconds.
            Some(TypedValue::Timestamp(ms)) => millis_to_unix_secs(*ms),
            Some(other) => return Err(GrantStoreError::CorruptIssuedAt {
                stored_text: format!("<{}>", other.type_description()),
            }),
            None => return Err(GrantStoreError::CorruptIssuedAt {
                stored_text: "<null>".into(),
            }),
        };

        // revoked_at: NULL or absent is live; anything else is revoked. A
        // value that does not read as a date reads as revoked at
        // UNREADABLE_REVOCATION_UNIX_SECS (fail closed), never as live.
        let revoked_at: Option<f64> = match row.get("revoked_at") {
            None | Some(TypedValue::Null) => None,
            Some(TypedValue::Timestamp(ms)) => Some(millis_to_unix_secs(*ms)),
            Some(TypedValue::Text(s)) => Some(revoked_at_from_text(s)),
            Some(_) => Some(UNREADABLE_REVOCATION_UNIX_SECS),
        };

        // scope_json and lifetime_json are TEXT in the type-tagged wire
        // form. A pre-1.17 form refuses with LegacyWireForm (fix-it:
        // `mootx01 upgrade`); the grant is never read in the old form. The
        // store's own reads (`decode_stored`) turn that into
        // UnconvertedWireForm on an estate already stamped 1.17.
        let scope = decode_scope_column(&text("scope_json")?)?;
        let lifetime = decode_lifetime_column(&text("lifetime_json")?)?;

        // Mode-4 decay columns (NULL for other modes). decay_started_at is a
        // TEXT/Timestamp date column parsed to Unix epoch seconds the same
        // way issued_at is; a non-date value is ignored (treated as absent) so
        // the documented default (started_at = issued_at) can fire.
        let decay_half_life: Option<i64> = match row.get("decay_half_life") {
            Some(TypedValue::Int(i)) => Some(*i),
            Some(TypedValue::Bitmap(i)) => Some(*i),
            Some(TypedValue::Float(f)) => Some(*f as i64),
            _ => None,
        };
        let decay_floor: Option<i64> = match row.get("decay_floor") {
            Some(TypedValue::Int(i)) => Some(*i),
            Some(TypedValue::Bitmap(i)) => Some(*i),
            Some(TypedValue::Float(f)) => Some(*f as i64),
            _ => None,
        };
        let decay_started_at: Option<f64> = match row.get("decay_started_at") {
            Some(TypedValue::Text(s)) => iso8601_text_to_unix_secs(s),
            Some(TypedValue::Timestamp(ms)) => Some(millis_to_unix_secs(*ms)),
            _ => None,
        };
        let custody_mode = Self::decode_custody_mode(
            &text("custody_mode")?,
            decay_half_life,
            decay_started_at,
            decay_floor,
            Some(issued_at_unix),
        )?;
        let reshare = Self::decode_reshare(&text("reshare")?)?;

        let content_level: i64 = match row.get("content_level") {
            Some(TypedValue::Int(i)) => *i,
            Some(TypedValue::Bitmap(i)) => *i,
            Some(TypedValue::Float(f)) => *f as i64,
            Some(TypedValue::Text(s)) => s.parse().unwrap_or(0),
            _ => 0,
        };

        let inference_budget: f64 = match row.get("inference_budget") {
            Some(TypedValue::Float(f)) => *f,
            Some(TypedValue::Int(i)) => *i as f64,
            _ => 0.0,
        };

        let signature: Vec<u8> = match row.get("signature") {
            Some(TypedValue::Blob(b)) => b.clone(),
            _ => vec![],
        };

        let grant = Grant {
            id,
            grantee_estate_id: grantee_id,
            scope,
            content_level,
            lifetime,
            custody_mode,
            re_share_permission: reshare,
            inference_remaining_budget: inference_budget,
            issued_at: issued_at_unix,
            signature,
        };
        Ok(StoredGrant { grant, revoked_at })
    }
}
