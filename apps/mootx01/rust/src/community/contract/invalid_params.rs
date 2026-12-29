//! `invalid_params`: the JSON-RPC error a refused tool argument raises.

use serving_lib::{JSONRPCError, JSONRPCErrorCode};

/// An `INVALID_PARAMS` error carrying `message`.
pub(crate) fn invalid_params(message: String) -> JSONRPCError {
    JSONRPCError::new(JSONRPCErrorCode::INVALID_PARAMS, message)
}

#[cfg(test)] #[path = "invalid_params_tests.rs"] mod tests;
