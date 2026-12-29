use serde_json::Value;

/// What the bridge decides to do with one raw client line, decided BEFORE any
/// backend transport is touched.
///
/// Three outcomes. An unreadable frame must not take the notification path: that
/// path forwards without reading a reply, so the backend's error reply would stay
/// on its stdout and desynchronize the session.
#[derive(Debug, Clone, PartialEq)]
pub enum FrameDisposition {
    /// A valid JSON-RPC envelope carrying an `id`. Served on the request path
    /// with the client's id preserved. `method` and `id` are carried alongside
    /// the parsed value because the classifier has already proved both present,
    /// so no downstream site needs to re-check or supply a fallback.
    Request {
        parsed: Value,
        method: String,
        id: Value,
    },
    /// A valid JSON-RPC envelope with no `id`: a real notification. Forwarded to
    /// both backends; no response is owed to the client.
    Notification,
    /// Unreadable, or readable but not a JSON-RPC envelope. Answered at the
    /// bridge with a JSON-RPC error and forwarded to NO backend.
    Reject { code: i64, message: String },
}
