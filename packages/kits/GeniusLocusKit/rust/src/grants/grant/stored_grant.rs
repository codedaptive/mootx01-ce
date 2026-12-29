// stored_grant.rs — StoredGrant, a grant as held in the store with its revocation instant.

use super::Grant;

/// A grant as held in the store, paired with its revocation instant.
#[derive(Debug)]
pub struct StoredGrant {
    pub grant: Grant,
    /// `None` while active; Unix epoch seconds when revoked. A
    /// stored `revoked_at` that does not read as a date reads as revoked at
    /// 0001-01-01T00:00:00Z (`grant_store::UNREADABLE_REVOCATION_UNIX_SECS`),
    /// never as `None`.
    pub revoked_at: Option<f64>,
}
