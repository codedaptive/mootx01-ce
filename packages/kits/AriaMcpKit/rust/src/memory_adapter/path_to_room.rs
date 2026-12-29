//! `path_to_room`: the room name a `/memories` path addresses.

use super::adapter_paths::MEMORIES_ROOT;

pub(super) fn path_to_room(path: &str) -> String {
    path.strip_prefix(MEMORIES_ROOT)
        .and_then(|tail| tail.strip_prefix('/'))
        .filter(|room| !room.is_empty())
        .unwrap_or("root")
        .to_string()
}
