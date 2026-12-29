//! `find_validated_group`: the stored session rebuilt at its stored
//! `generatedAt`, the duplicate group and choice found in it, and the group's
//! older drawers by their stored ids.

use std::collections::BTreeSet;

use locus_kit::drawer::Drawer;
use serde_json::{json, Value};

use super::persisted_session::{PersistedSession, IN_PROGRESS};
use super::reencode_fractional_iso8601::reencode_fractional_iso8601;
use super::validated_group::ValidatedGroup;
use crate::review::{generate_session_with_state, DrawerInput, ReviewKind};

/// Rebuilds the stored session at its stored `generatedAt`, so its ids are the
/// ones the caller was shown, and finds the group and choice. A `generatedAt`
/// without fractional seconds finds nothing. Returns the
/// group's older drawers (all but the newest) by their stored ids.
pub(super) fn find_validated_group(
    group_id: &str,
    choice_id: &str,
    drawers: &[Drawer],
    inputs: &[DrawerInput],
    persisted: &PersistedSession,
) -> Option<ValidatedGroup> {
    let generated_at = reencode_fractional_iso8601(&persisted.generated_at)?;
    let kind = ReviewKind::from_str(&persisted.kind)?;
    let session = generate_session_with_state(
        kind,
        inputs,
        &generated_at,
        &BTreeSet::new(),
        &BTreeSet::new(),
        json!({"state": IN_PROGRESS}),
    );
    let group = session["duplicateGroups"].as_array()?.iter().find(|g| g["id"] == group_id)?;
    group["choices"].as_array()?.iter().find(|c| c["id"] == choice_id)?;
    let older_row_ids = group["recordIDs"]
        .as_array()?
        .iter()
        .skip(1)
        .filter_map(Value::as_str)
        .filter_map(|record_id| {
            drawers
                .iter()
                .find(|d| d.id.eq_ignore_ascii_case(record_id)) // id-binding: stored-row key
                .map(|d| d.id.clone())
        })
        .collect();
    Some(ValidatedGroup { older_row_ids })
}

#[cfg(test)] #[path = "find_validated_group_tests.rs"] mod tests;
