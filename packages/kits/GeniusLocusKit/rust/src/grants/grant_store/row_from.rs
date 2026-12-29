// row_from.rs — GrantStore::row_from, the encoding of a `Grant` into its column dictionary.

use std::collections::BTreeMap;
use persistence_kit::types::TypedValue;
use substrate_types::epoch_millis::epoch_millis_from_secs;

use super::super::grant::{CustodyMode, Grant};
use super::{GrantStore, GrantStoreError};

impl GrantStore {
    /// Encode a `Grant` into a column dictionary for upsert.
    /// `revoked_at` is omitted at insert; it is written only by `revoke`.
    pub(super) fn row_from(grant: &Grant) -> Result<BTreeMap<String, TypedValue>, GrantStoreError> {
        let scope_json = serde_json::to_string(&grant.scope)
            .map_err(|e| GrantStoreError::StorageFailure(format!("scope encode: {e}")))?;
        let lifetime_json = serde_json::to_string(&grant.lifetime)
            .map_err(|e| GrantStoreError::StorageFailure(format!("lifetime encode: {e}")))?;
        let mut map: BTreeMap<String, TypedValue> = BTreeMap::new();
        map.insert("id".to_string(), TypedValue::Text(grant.id.to_string()));
        map.insert("grantee_id".to_string(), TypedValue::Text(grant.grantee_estate_id.to_string()));
        map.insert("scope_json".to_string(), TypedValue::Text(scope_json));
        map.insert("content_level".to_string(), TypedValue::Int(grant.content_level));
        // The bare discriminant — mode-4 decay parameters ride in the
        // dedicated decay_* columns, not the token.
        map.insert("custody_mode".to_string(), TypedValue::Text(grant.custody_mode.column_token().to_string()));
        map.insert("lifetime_json".to_string(), TypedValue::Text(lifetime_json));
        map.insert("reshare".to_string(), TypedValue::Text(grant.re_share_permission.signing_token().to_string()));
        map.insert("inference_budget".to_string(), TypedValue::Float(grant.inference_remaining_budget));
        // Dates are native timestamps (epoch milliseconds, rounded to the
        // nearest by `epoch_millis_from_secs`). The backend applies the shared
        // clamp (PERSISTENCEKIT_SPEC I-3): SQLite stores the canonical
        // millisecond text, PostgreSQL a TIMESTAMPTZ.
        map.insert("issued_at".to_string(), TypedValue::Timestamp(epoch_millis_from_secs(grant.issued_at)));
        map.insert("signature".to_string(), TypedValue::Blob(grant.signature.clone()));
        // Mode-4 (TimeAging) persists its decay policy into dedicated columns.
        // Every other mode leaves them absent (NULL on insert).
        if let CustodyMode::TimeAging(policy) = &grant.custody_mode {
            map.insert("decay_half_life".to_string(), TypedValue::Int(policy.half_life_seconds));
            map.insert(
                "decay_started_at".to_string(),
                TypedValue::Timestamp(epoch_millis_from_secs(policy.started_at)),
            );
            map.insert("decay_floor".to_string(), TypedValue::Int(policy.floor));
        }
        Ok(map)
    }
}
