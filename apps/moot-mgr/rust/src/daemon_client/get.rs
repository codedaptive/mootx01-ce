use super::get_capped::get_capped;
use super::max_proxy_response_bytes::MAX_PROXY_RESPONSE_BYTES;

/// Issue a raw HTTP/1.0 GET for the given path against `host:port`.
///
/// Returns `Some(body_bytes)` for a 200 response with a complete, bounded head
/// and an EOF-terminated body below the production 10 MiB cap, within one total
/// 3 s budget. Only body bytes count toward that cap; the response head has its
/// own inclusive 64 KiB bound. Redirects are not followed.
///
/// All typed failures from `get_capped` become `None`, the callers' signal to
/// fall back to the honest degraded state.
pub fn get(host: &str, port: u16, path: &str) -> Option<Vec<u8>> {
    get_capped(host, port, path, MAX_PROXY_RESPONSE_BYTES).ok()
}
