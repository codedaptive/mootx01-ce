use uuid::Uuid;

use crate::v2::core_memory::{V2FetchArguments, V2FetchReference, MEMORY_GET_TOOL};

pub(super) fn placeholder_fetch(memory_id: Uuid) -> V2FetchReference { V2FetchReference { tool: MEMORY_GET_TOOL, arguments: V2FetchArguments { memory_id: memory_id.to_string() } } }
