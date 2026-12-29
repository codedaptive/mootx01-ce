use super::{sanitize, DEFAULT_ROOM, DEFAULT_WING};
use crate::note_ir::NoteIR;

/// Derive (wing, room) from a note's `path_components`, sanitizing each:
///   `[]` → (default, default); `[a]` → (a, default);
///   `[a, b, ...]` → (a, join(b..) with "/").
pub fn placement(note: &NoteIR) -> (String, String) {
    let parts = &note.path_components;
    match parts.len() {
        0 => (DEFAULT_WING.to_owned(), DEFAULT_ROOM.to_owned()),
        1 => {
            let w = sanitize(&parts[0]);
            (
                if w.is_empty() { DEFAULT_WING.to_owned() } else { w },
                DEFAULT_ROOM.to_owned(),
            )
        }
        _ => {
            let w = sanitize(&parts[0]);
            let room_raw = parts[1..]
                .iter()
                .map(|p| sanitize(p))
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join("/");
            (
                if w.is_empty() { DEFAULT_WING.to_owned() } else { w },
                if room_raw.is_empty() { DEFAULT_ROOM.to_owned() } else { room_raw },
            )
        }
    }
}
