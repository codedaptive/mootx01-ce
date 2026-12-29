//! `ControlResponse::of_control`, `of_admin` and their shared encode.

use super::control_response::ControlResponse;
use crate::admin_payloads::EstateAdminResult;
use crate::api_payloads::{encode_sorted, ControlResult};

impl ControlResponse {
    /// Wrap a `ControlResult`, encoding it once.
    pub fn of_control(result: &ControlResult) -> Self {
        Self::encode(result.ok, result)
    }

    /// Wrap an `EstateAdminResult`, encoding it once.
    pub fn of_admin(result: &EstateAdminResult) -> Self {
        Self::encode(result.ok, result)
    }

    fn encode<T: serde::Serialize>(ok: bool, value: &T) -> Self {
        match encode_sorted(value) {
            Ok(json) => ControlResponse { ok, json },
            Err(_) => ControlResponse {
                ok: false,
                json: br#"{"detail":"encode","ok":false}"#.to_vec(),
            },
        }
    }
}
