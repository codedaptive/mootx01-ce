//! `invalid_argument`: the `INVALID_PARAMS` error `moot_monitoring_status` raises for any argument.

use super::*;

pub(super) fn invalid_argument(path: &str, message: &str) -> JSONRPCError {
    JSONRPCError {
        code: JSONRPCErrorCode::INVALID_PARAMS,
        message: message.to_owned(),
        data: Some(json!({
            "code": "invalid_argument",
            "path": crate::v2::codec::json_path(path),
            "message": message,
            "correction": "Call moot_monitoring_status with an empty arguments object."
        })),
    }
}
