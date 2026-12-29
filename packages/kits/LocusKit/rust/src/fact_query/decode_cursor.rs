use super::*;

pub(super) fn decode_cursor(token: &str) -> Option<Cursor> {
    if token.len()%2 != 0 { return None; }
    let bytes = (0..token.len()).step_by(2).map(|i| u8::from_str_radix(&token[i..i+2],16).ok()).collect::<Option<Vec<_>>>()?;
    serde_json::from_slice(&bytes).ok()
}
