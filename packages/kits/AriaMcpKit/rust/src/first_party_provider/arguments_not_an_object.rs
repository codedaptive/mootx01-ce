//! The refusal of `tools/call` arguments that are not an object.

use serving_lib::{JSONRPCError, JSONRPCErrorCode};

pub(crate) fn arguments_not_an_object() -> JSONRPCError {
    JSONRPCError::new(JSONRPCErrorCode::INVALID_PARAMS, "tools/call arguments must be an object")
}
