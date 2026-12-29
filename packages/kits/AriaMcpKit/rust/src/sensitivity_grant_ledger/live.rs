//! `live`: a tier's grant when it is live, failing closed.

use std::sync::Mutex;

use super::grant::Grant;

/// The tier's grant when it is live at `now_ms`. Fails closed: a poisoned
/// mutex or an expired grant reads as no grant.
pub(super) fn live(tier: &Mutex<Option<Grant>>, now_ms: i64) -> Option<Grant> {
    tier.lock().ok().and_then(|guard| *guard).filter(|grant| now_ms < grant.until_ms)
}
