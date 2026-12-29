use super::*;

pub(super) fn encode_cursor(cursor: &Cursor) -> String { serde_json::to_vec(cursor).unwrap_or_default().iter().map(|b|format!("{b:02x}")).collect() }
