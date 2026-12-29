use std::collections::HashMap;

use cognition_kit::PreciseMatch;

use super::distinct_parent_ids;

/// Sets each match's `room` to the room display name of its drawer's parent
/// node. `parents` maps match id to parent node id. `resolve` is called at most
/// once, with [`distinct_parent_ids`] of the matches' parents, and not at all
/// when none remains. A match absent from `parents`, or whose parent `resolve`
/// does not return, gets `""`. The count and order of `matches` never change.
///
/// # Errors
/// The error `resolve` returns, with `matches` left unchanged.
pub(crate) fn fill_match_rooms_with<F, E>(
    matches: &mut [PreciseMatch],
    parents: &HashMap<String, String>,
    resolve: F,
) -> Result<(), E>
where
    F: FnOnce(&[String]) -> Result<HashMap<String, (String, String)>, E>,
{
    let ids = distinct_parent_ids(
        matches
            .iter()
            .filter_map(|matched| parents.get(&matched.id).map(String::as_str)),
    );
    let names = if ids.is_empty() { HashMap::new() } else { resolve(&ids)? };
    for matched in matches.iter_mut() {
        matched.room = parents
            .get(&matched.id)
            .and_then(|parent| names.get(parent))
            .map(|(_, room)| room.clone())
            .unwrap_or_default();
    }
    Ok(())
}
