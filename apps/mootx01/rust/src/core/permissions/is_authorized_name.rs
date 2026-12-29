//! `is_authorized_name`: the one retired-name predicate the filter calls.

use super::retired_tool_names::RETIRED_TOOL_NAMES;

/// Single predicate: returns true for any name that is not in RETIRED_TOOL_NAMES.
/// `authorized_names_owned` calls this so the rule lives in one place.
pub(super) fn is_authorized_name(name: &str) -> bool {
    !RETIRED_TOOL_NAMES.contains(&name)
}
