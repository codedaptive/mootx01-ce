use std::collections::HashMap;

use super::distinct_parent_ids;

/// Resolves `ids` to `(wing, room)` display names through `resolve`, after
/// [`distinct_parent_ids`]. Returns an empty map without calling `resolve`
/// when no id remains; otherwise `resolve`'s result, error included, as is.
pub(crate) fn resolve_room_names_with<'a, I, F, E>(
    ids: I,
    resolve: F,
) -> Result<HashMap<String, (String, String)>, E>
where
    I: IntoIterator<Item = Option<&'a str>>,
    F: FnOnce(&[String]) -> Result<HashMap<String, (String, String)>, E>,
{
    let list = distinct_parent_ids(ids);
    if list.is_empty() {
        Ok(HashMap::new())
    } else {
        resolve(&list)
    }
}
