//! `not_found`: the 404 reply.

pub(super) fn not_found() -> (u16, String, Vec<u8>) {
    (404, "text/plain; charset=utf-8".to_string(), b"not found".to_vec())
}
