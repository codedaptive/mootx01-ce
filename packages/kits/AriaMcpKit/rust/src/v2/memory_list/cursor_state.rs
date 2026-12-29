//! `CursorState`: the live cursor sessions and their total serialized size.

use std::collections::HashMap;

use super::cursor_session::CursorSession;

pub(super) struct CursorState {
    pub(super) sessions: HashMap<String, CursorSession>,
    pub(super) serialized_bytes: usize,
}
