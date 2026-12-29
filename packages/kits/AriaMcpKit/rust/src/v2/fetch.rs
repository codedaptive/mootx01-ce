//! The fetch reference a v2 result row carries.

use uuid::Uuid;

use crate::v2::codec::canonical_uuid;
use crate::v2::core_memory::{V2FetchArguments, V2FetchReference, MEMORY_GET_TOOL};

/// The `moot_memory_get` call that fetches the memory `memory_id` in full.
pub(crate) fn fetch(memory_id: Uuid) -> V2FetchReference {
    V2FetchReference {
        tool: MEMORY_GET_TOOL,
        arguments: V2FetchArguments { memory_id: canonical_uuid(memory_id) },
    }
}
