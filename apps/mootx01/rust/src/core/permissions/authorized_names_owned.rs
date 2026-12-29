//! `authorized_names_owned`: the owned retired-name filter.

use super::is_authorized_name::is_authorized_name;

/// Filter `names` to those not in `RETIRED_TOOL_NAMES`. Owned form used by
/// grant, grant_tiered, and migrate_tiers so the filter is applied uniformly
/// on every path, matching Swift's three-site coverage of authorizedToolNames.
pub(super) fn authorized_names_owned(names: Vec<String>) -> Vec<String> {
    names
        .into_iter()
        .filter(|n| is_authorized_name(n.as_str()))
        .collect()
}

#[cfg(test)]
#[path = "authorized_names_owned_tests.rs"]
mod tests;
