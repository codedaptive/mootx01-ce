use super::*;

/// Whether a stored drawers row is already gone here: its state is
/// tombstoned (an expunge, local or a peer's), or `tombstonedAt` is set.
/// Every reader that hides a gone drawer reads either marker.
pub(super) fn gone_here(values: &BTreeMap<String, TypedValue>) -> bool {
    adjective(values).is_some_and(|bits| bits & 0x3F == RowState::Tombstoned as i64)
        || values.get("tombstonedAt").is_some_and(|stamp| !matches!(stamp, TypedValue::Null))
}
