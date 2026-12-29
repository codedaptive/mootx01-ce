//! `withdraw_drawer`: withdraw one adapter drawer.

use super::storage_failure::storage_failure;
use crate::estate_registry::OpenEstate;
use locus_kit::drawer::Drawer;

/// Withdraw `drawer`; a failure is the withdrawing storage-failure reply
/// naming `path`.
pub(super) fn withdraw_drawer(estate: &OpenEstate, drawer: &Drawer, path: &str, reason: &str, now: i64)
    -> Result<(), serde_json::Value>
{
    let coord = estate.coord.lock().unwrap();
    coord.withdraw(&estate.handle, &drawer.id, Some(reason), now)
        .map_err(|e| storage_failure(&format!("withdrawing {path}"), &e))
}
