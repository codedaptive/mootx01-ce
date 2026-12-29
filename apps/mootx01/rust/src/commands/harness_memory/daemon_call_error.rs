/// Why an estate call failed.
///
/// Callers that only need a message use `to_string`; callers that branch
/// on the refusal (`estate_list` restarts on a stale cursor, `estate_get`
/// treats `memory_not_found` as "no row") match on `Refused { code, .. }`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DaemonCallError {
    /// The frame did not reach the daemon or came back unreadable: a network
    /// error, a non-200 status, or a body that is not the expected JSON.
    Transport(String),
    /// The daemon answered HTTP 200 and refused the call. An ARIA v2 refusal
    /// carries `result.isError: true` and `result.structuredContent.error`
    /// `{code, message}` with no `data`; `code` is empty when the refusal
    /// names none. A top-level JSON-RPC `error` object maps to code
    /// `rpc_error` with its message.
    Refused { code: String, message: String },
}
