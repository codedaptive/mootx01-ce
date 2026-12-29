//! `ValidatedGroup`: a validated duplicate group's older drawers, as
//! `find_validated_group` finds them.
//!
//! No test file of its own: a plain record with no behaviour.

/// The older drawers of a validated duplicate group, by their stored ids.
pub(super) struct ValidatedGroup {
    pub(super) older_row_ids: Vec<String>,
}
