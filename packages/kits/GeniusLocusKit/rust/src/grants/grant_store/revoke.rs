// revoke.rs — GrantStore revocation: `revoke` (ISO-8601 text), `revoke_at_unix`
// and the conditional write both use.

use std::collections::BTreeMap;
use uuid::Uuid;
use persistence_kit::predicate::StoragePredicate;
use persistence_kit::timestamp::parse_iso8601;
use persistence_kit::types::{Column, TypedValue};
use substrate_types::epoch_millis::epoch_millis_from_secs;

use super::{GrantStore, GrantStoreError};

impl GrantStore {
    /// Mark a grant revoked at `now_iso8601`, returning whether this call
    /// wrote the revocation. The write matches only a row whose `revoked_at`
    /// is NULL, so a second revoke keeps the first revocation instant and
    /// returns `false`; an absent grant also returns `false`. Reads no column of
    /// the grant, so a grant with a value that does not decode is still
    /// revoked.
    ///
    /// `now_iso8601` is read through the PersistenceKit codec
    /// (`timestamp::parse_iso8601`: the canonical millisecond form, the
    /// whole-second form, any fraction, a numeric offset). Text it does not
    /// read is refused with `InvalidRevocationTime` and nothing is written.
    pub fn revoke(&self, id: Uuid, now_iso8601: &str) -> Result<bool, GrantStoreError> {
        let ms = parse_iso8601(now_iso8601).ok_or_else(|| GrantStoreError::InvalidRevocationTime {
            text: now_iso8601.to_string(),
        })?;
        self.revoke_at_millis(id, ms)
    }

    /// Mark a grant revoked, supplying `now` as Unix epoch seconds. Keeps an
    /// earlier `revoked_at`, as `revoke` does.
    pub fn revoke_at_unix(&self, id: Uuid, now_unix: f64) -> Result<bool, GrantStoreError> {
        self.revoke_at_millis(id, epoch_millis_from_secs(now_unix))
    }

    /// Write `revoked_at` as a native timestamp (epoch milliseconds). The
    /// backend applies the shared clamp (PERSISTENCEKIT_SPEC I-3): SQLite
    /// stores the canonical millisecond text, PostgreSQL a TIMESTAMPTZ. The
    /// predicate adds `revoked_at IS NULL` so the first revocation instant
    /// stands; a non-NULL value that does not decode already reads as revoked
    /// (I-9a) and is left in place. Returns whether this call wrote the
    /// revocation: `false` when the grant is absent or already revoked. The
    /// decision is the conditional update's own affected-row count, so of two
    /// revokes of one grant racing on one database (separate store instances:
    /// another coordinator, a direct `GrantStore` user, or another process)
    /// only the one whose update matched the pending row returns `true`, and
    /// only it audits.
    fn revoke_at_millis(&self, id: Uuid, ms: i64) -> Result<bool, GrantStoreError> {
        let pred = StoragePredicate::And(vec![
            locus_kit::id_binding::id_eq(Column::new("grants", "id"), &id),
            StoragePredicate::IsNull(Column::new("grants", "revoked_at")),
        ]);
        let mut values: BTreeMap<String, TypedValue> = BTreeMap::new();
        values.insert("revoked_at".to_string(), TypedValue::Timestamp(ms));
        let written = self.storage.row_store().update("grants", values, &pred)?;
        Ok(written > 0)
    }
}
