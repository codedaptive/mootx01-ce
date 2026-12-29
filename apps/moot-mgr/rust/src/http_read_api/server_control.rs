//! `HttpReadApi::handle_control` and `apply_control`: the gated control verbs.

use super::control_response::ControlResponse;
use super::http_request::HttpRequest;
use super::server::HttpReadApi;
use crate::api_payloads::ControlResult;
use crate::manager_lane::apply_lane_control;

impl HttpReadApi {
    // MARK: - Control surface (gated)

    /// Handle a POST /api/control/* request: enforce the bearer token, then apply
    /// the verb. Host and Origin were already checked by `request_gate`, which
    /// `serve` runs before routing.
    pub(super) fn handle_control(&self, request: &HttpRequest) -> (u16, String, Vec<u8>) {
        // 1. Bearer token check (constant-time compare).
        if !self.is_authorized(request.bearer_token.as_deref()) {
            return (
                401,
                "application/json".to_string(),
                br#"{"error":"unauthorized"}"#.to_vec(),
            );
        }
        // 2. Apply the verb.
        let response = self.apply_control(&request.path, &request.body);
        let status = if response.ok { 200 } else { 400 };
        (status, "application/json".to_string(), response.json)
    }

    /// Apply a control verb identified by the request path. Shared by the HTTP
    /// control surface and (via `ControlChannel`) the UDS surface, so both gated
    /// surfaces have identical semantics. Read/retention verbs return a
    /// `ControlResult`; admin verbs return an `EstateAdminResult`; lane verbs return a
    /// `LaneControlResult` (`manager_lane::apply_lane_control`).
    ///
    /// Verbs:
    ///   POST /api/control/monitoring/on    → enable monitoring
    ///   POST /api/control/monitoring/off   → disable monitoring
    ///   POST /api/control/retention        → set retention; body {"seconds":N}
    ///   POST /api/control/topology/default-view → set the default topology view; body {"view":"<id>"}
    ///   POST /api/control/estate/provision → provision a new estate
    ///   POST /api/control/estate/quiesce|drain → lifecycle
    ///   POST /api/control/lane/setup       → manager-lane setup; body {"code","password"}
    ///   POST /api/control/lane/connect     → manager-lane connect; body {"password"}
    ///   POST /api/control/lane/status      → manager-lane status
    ///
    /// Any other path, `/api/control/estate/destroy` included, gets the
    /// unknown-verb result: moot-mgr does not remove estates (R-13 (MOOT_MGR_SPEC §16, Estate removal);
    /// see BUG-16 (docs/reference/MOOT_MGR_INTERFACE.md)).
    pub fn apply_control(&self, path: &str, body: &[u8]) -> ControlResponse {
        // Test-only: a seam may hold the dispatch here, before any verb work (see `ControlSeam`).
        #[cfg(test)]
        if let Some(seam) = &self.control_seam {
            (seam.on_dispatch_entry)(path);
        }
        match path {
            "/api/control/monitoring/on" => {
                match self.manager.lock().unwrap().set_monitoring(true) {
                    Ok(()) => ControlResponse::of_control(&ControlResult::new(true, "monitoring: ON")),
                    Err(_) => ControlResponse::of_control(&ControlResult::new(false, "error")),
                }
            }
            "/api/control/monitoring/off" => {
                match self.manager.lock().unwrap().set_monitoring(false) {
                    Ok(()) => ControlResponse::of_control(&ControlResult::new(true, "monitoring: OFF")),
                    Err(_) => ControlResponse::of_control(&ControlResult::new(false, "error")),
                }
            }
            "/api/control/retention" => {
                let seconds = serde_json::from_slice::<serde_json::Value>(body)
                    .ok()
                    .and_then(|v| v.get("seconds").and_then(|s| s.as_i64()))
                    .filter(|s| *s > 0);
                match seconds {
                    Some(s) => match self.manager.lock().unwrap().set_retention(s) {
                        Ok(()) => ControlResponse::of_control(&ControlResult::new(
                            true,
                            format!("retention: {s}s"),
                        )),
                        Err(_) => ControlResponse::of_control(&ControlResult::new(
                            false,
                            "invalid retention seconds",
                        )),
                    },
                    None => ControlResponse::of_control(&ControlResult::new(
                        false,
                        "invalid retention seconds",
                    )),
                }
            }
            "/api/control/topology/default-view" => {
                let view = serde_json::from_slice::<serde_json::Value>(body)
                    .ok()
                    .and_then(|v| v.get("view").and_then(|s| s.as_str()).map(str::to_string));
                match view {
                    Some(id) if self.manager.lock().unwrap().set_topology_default_view(&id).is_ok() => {
                        ControlResponse::of_control(&ControlResult::new(true, format!("topology default view: {id}")))
                    }
                    _ => ControlResponse::of_control(&ControlResult::new(false, "unknown topology view")),
                }
            }
            "/api/control/estate/provision"
            | "/api/control/estate/quiesce"
            | "/api/control/estate/drain" => self.apply_admin_control(path, body),
            "/api/control/lane/setup" | "/api/control/lane/connect" | "/api/control/lane/status" => {
                apply_lane_control(path, body, &self.lane_client, Some(&self.lane_keep_alive))
            }
            _ => ControlResponse::of_control(&ControlResult::new(false, "unknown control verb")),
        }
    }
}
