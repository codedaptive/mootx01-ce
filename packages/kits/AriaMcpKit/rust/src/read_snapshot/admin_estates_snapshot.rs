//! `admin_estates_snapshot`: the body of GET /api/admin/estates.

use crate::estate_host::EstateHostStatus;
use crate::estate_registry::EstateRegistry;

use super::admin_estate_entries::admin_estate_entries;
use super::ReadSnapshot;

/// GET /api/admin/estates: the estates this serve names, as `{"hosted": [...]}`.
/// The entries, their order and their words are `admin_estate_entries`'s.
pub(crate) fn admin_estates_snapshot(
    registry: &EstateRegistry,
    roster: &[EstateHostStatus],
) -> ReadSnapshot {
    let body = serde_json::json!({"hosted": admin_estate_entries(registry, roster)});
    ReadSnapshot {
        status: 200,
        body: serde_json::to_vec(&body).unwrap_or_else(|_| br#"{"hosted":[]}"#.to_vec()),
    }
}
