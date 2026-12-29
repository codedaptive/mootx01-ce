//! `HttpRequest`: the parsed request fields the read API routes on.

/// A parsed HTTP request — only the fields the read-API routes on.
pub(super) struct HttpRequest {
    pub(super) method: String,
    /// Path without the query string.
    pub(super) path: String,
    /// Raw query string (after '?'), empty when absent.
    pub(super) query: String,
    /// The Authorization bearer token, if present.
    pub(super) bearer_token: Option<String>,
    /// The Origin header, if present.
    pub(super) origin: Option<String>,
    /// The Accept header, if present. Read by `wants_event_stream` in `serve`.
    pub(super) accept: Option<String>,
    /// The Host header, if present. Checked by `request_gate` on every request
    /// (DNS-rebinding guard): a present Host that is not a loopback address is
    /// refused 421.
    pub(super) host: Option<String>,
    /// The declared Content-Length, before any cap. 0 when the header is absent; an
    /// invalid or differing repeated value ends `read_request` with `None` and never
    /// reaches this field. Kept apart from `body.len()` so that a short or
    /// over-cap body can be told apart from a complete one.
    pub(super) content_length: usize,
    /// The request body bytes, at most min(content_length, MAX_BODY_BYTES) long.
    pub(super) body: Vec<u8>,
}
