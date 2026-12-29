//! `vpath`: the `/memories` path of a room name.

use super::adapter_paths::MEMORIES_ROOT;

pub(super) fn vpath(room: &str) -> String { format!("{MEMORIES_ROOT}/{room}") }
