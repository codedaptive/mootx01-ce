//! `HttpReadApi::apply_admin_control`: the admin verbs on `EstateAdmin`, and their error union.

use super::control_response::ControlResponse;
use super::server::HttpReadApi;
use super::unix_now_secs::unix_now_secs;
use crate::admin_payloads::{EstateAdminRequest, EstateAdminResult, EstateLifecycleRequest};
use crate::estate_admin::AdminError;

impl HttpReadApi {
    /// Dispatch an admin verb to the `EstateAdmin` engine. Reached only from
    /// `apply_control`, so only after the caller's gate: the request gate and
    /// bearer token over HTTP, or the 0600 socket over UDS.
    pub(super) fn apply_admin_control(&self, path: &str, body: &[u8]) -> ControlResponse {
        // `now` (epoch seconds) is passed to `provision`, which stamps the new estate with it.
        let now = unix_now_secs() as i64;
        let mut admin = self.admin.lock().unwrap();
        let result: Result<EstateAdminResult, AdminControlError> = match path {
            "/api/control/estate/provision" => {
                serde_json::from_slice::<EstateAdminRequest>(body)
                    .map_err(AdminControlError::Decode)
                    .and_then(|req| admin.provision(&req, now).map_err(AdminControlError::Admin))
            }
            "/api/control/estate/quiesce" => {
                serde_json::from_slice::<EstateLifecycleRequest>(body)
                    .map_err(AdminControlError::Decode)
                    .and_then(|req| admin.quiesce(&req).map_err(AdminControlError::Admin))
            }
            "/api/control/estate/drain" => {
                serde_json::from_slice::<EstateLifecycleRequest>(body)
                    .map_err(AdminControlError::Decode)
                    .and_then(|req| admin.drain(&req).map_err(AdminControlError::Admin))
            }
            _ => Ok(EstateAdminResult::of(false, "unknown admin verb")),
        };
        match result {
            Ok(r) => ControlResponse::of_admin(&r),
            Err(AdminControlError::Decode(e)) => ControlResponse::of_admin(&EstateAdminResult::of(
                false,
                format!("malformed admin request body: {e}"),
            )),
            Err(AdminControlError::Admin(e)) => {
                // Map the engine's structured errors to a refusal result.
                ControlResponse::of_admin(&EstateAdminResult::of(false, admin_error_detail(&e)))
            }
        }
    }
}

/// Internal error union for admin-verb dispatch (decode vs engine).
enum AdminControlError {
    Decode(serde_json::Error),
    Admin(AdminError),
}

/// Human-readable detail for an `AdminError`.
fn admin_error_detail(e: &AdminError) -> String {
    e.detail()
}
