use std::collections::HashMap;

use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;

use crate::error::SubstrateError;
use super::resolve_room_names_with;

/// Resolves the parent node ids `ids` to `(wing, room)` display names with
/// GLK `EstateCoordinator::try_resolve_drawer_node_names`, skipping the call
/// when no non-empty id remains. An id the estate does not know is absent from
/// the returned map. A resolver error is returned as a `SubstrateError` with
/// operation `"try_resolve_drawer_node_names"`.
pub(crate) fn resolve_room_names<'a, I>(
    coord: &EstateCoordinator,
    handle: &EstateHandle,
    ids: I,
) -> Result<HashMap<String, (String, String)>, SubstrateError>
where
    I: IntoIterator<Item = Option<&'a str>>,
{
    resolve_room_names_with(ids, |list| {
        coord
            .try_resolve_drawer_node_names(handle, list)
            .map_err(|e| SubstrateError::new("try_resolve_drawer_node_names", format!("{e:?}")))
    })
}
