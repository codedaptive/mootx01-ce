//! `MemoryListCursorStore`: the server's memory list cursor sessions.

use std::sync::Mutex;

use super::cursor_state::CursorState;

pub(crate) struct MemoryListCursorStore {
    pub(super) state: Mutex<CursorState>,
}
