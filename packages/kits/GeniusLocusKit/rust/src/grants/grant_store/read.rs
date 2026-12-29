// read.rs — GrantStore's reads: `exists`, `get` (the strictest copy) and the
// active and expired listings.

use uuid::Uuid;
use persistence_kit::predicate::StoragePredicate;
use persistence_kit::types::Column;

use super::super::grant::{Grant, StoredGrant};
use super::{GrantStore, GrantStoreError};

impl GrantStore {
    /// Whether a grant row with `id` exists, by a SQL count keyed on the id.
    /// Decodes no column, so it answers for a grant whose stored values do
    /// not read. The coordinator's revoke uses it to report `GrantNotFound`
    /// without reading the grant.
    pub fn exists(&self, id: Uuid) -> Result<bool, GrantStoreError> {
        let pred = locus_kit::id_binding::id_eq(Column::new("grants", "id"), &id);
        Ok(self.storage.row_store().count("grants", Some(&pred))? > 0)
    }

    /// Fetch a stored grant by id, or `None` if absent.
    ///
    /// The id matches either stored spelling (LOCUSKIT_SPEC § ID binding), so
    /// a grant written under both spellings can answer with two rows. The answer
    /// is then the stricter one: a revoked copy if any copy is revoked, otherwise
    /// the copy with the smallest remaining budget.
    pub fn get(&self, id: Uuid) -> Result<Option<StoredGrant>, GrantStoreError> {
        let pred = locus_kit::id_binding::id_eq(Column::new("grants", "id"), &id);
        let rows = self.storage.row_store().query(
            "grants",
            Some(&pred),
            &[],
            None,
            None,
        )?;
        let copies = rows.iter().map(|r| self.decode_stored(r)).collect::<Result<Vec<_>, _>>()?;
        Ok(Self::strictest(copies))
    }

    /// The stricter of the copies of one grant: a revoked one first, then the
    /// smallest remaining budget. `None` for no copy.
    fn strictest(copies: Vec<StoredGrant>) -> Option<StoredGrant> {
        copies.into_iter().min_by(|a, b| {
            b.revoked_at
                .is_some()
                .cmp(&a.revoked_at.is_some())
                .then(a.grant.inference_remaining_budget.total_cmp(&b.grant.inference_remaining_budget))
        })
    }

    /// Every grant with no `revoked_at` set, as `StoredGrant` structs.
    ///
    /// Active means the row has `revoked_at IS NULL`. Expiry filtering
    /// is done in Rust after load (not in SQL) because the lifetime sum type
    /// is stored as JSON.
    pub fn active_stored(&self) -> Result<Vec<StoredGrant>, GrantStoreError> {
        let pred = StoragePredicate::IsNull(Column::new("grants", "revoked_at"));
        let rows = self.storage.row_store().query(
            "grants",
            Some(&pred),
            &[],
            None,
            None,
        )?;
        rows.iter().map(|r| self.decode_stored(r)).collect()
    }

    /// Every active (non-revoked) grant as `Grant` values.
    pub fn active_grants(&self) -> Result<Vec<Grant>, GrantStoreError> {
        Ok(self.active_stored()?.into_iter().map(|sg| sg.grant).collect())
    }

    /// Non-revoked grants that appear active at `now` (Unix epoch seconds)
    /// — revoked_at IS NULL AND not yet expired.
    ///
    /// Used by the coordinator's `federated_recall` to filter active grants.
    pub fn active(&self, now: f64) -> Result<Vec<StoredGrant>, GrantStoreError> {
        let stored = self.active_stored()?;
        Ok(stored.into_iter().filter(|sg| {
            match sg.grant.lifetime.expiry(sg.grant.issued_at) {
                None => true,
                Some(expiry) => now <= expiry,
            }
        }).collect())
    }

    /// Non-revoked grants that have expired strictly before `now`
    /// (Unix epoch seconds).
    pub fn expired(&self, now: f64) -> Result<Vec<Grant>, GrantStoreError> {
        let stored = self.active_stored()?;
        Ok(stored.into_iter()
            .filter(|sg| {
                match sg.grant.lifetime.expiry(sg.grant.issued_at) {
                    None => false,
                    Some(expiry) => expiry < now,
                }
            })
            .map(|sg| sg.grant)
            .collect())
    }
}
