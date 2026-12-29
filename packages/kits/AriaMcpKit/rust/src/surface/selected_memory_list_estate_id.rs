//! `selected_memory_list_estate_id`: the estate id of the selected (default) estate.

use super::*;

pub(super) fn selected_memory_list_estate_id(registry: &crate::estate_registry::EstateRegistry) -> Uuid {
    Uuid::from_bytes(registry.default.handle.estate_uuid)
}
