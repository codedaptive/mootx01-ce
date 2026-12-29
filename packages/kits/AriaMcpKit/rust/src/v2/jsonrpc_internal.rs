use serving_lib::{JSONRPCError, JSONRPCErrorCode};

/// A reply that failed to serialize, as the JSON-RPC internal error.
pub(crate) fn jsonrpc_internal(error: serde_json::Error) -> JSONRPCError {
    JSONRPCError::new(JSONRPCErrorCode::INTERNAL_ERROR, error.to_string())
}
