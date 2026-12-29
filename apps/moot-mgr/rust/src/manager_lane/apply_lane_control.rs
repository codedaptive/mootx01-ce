//! The `lane/*` control verbs (S-527; MOOT_MGR_SPEC §14): `HttpReadApi::apply_control`
//! hands each to `apply_lane_control`, which runs it on the manager-lane client as a check
//! and hands that check to the keep-alive (S-555).

use serde::Deserialize;

use super::decode_json_object::decode_json_object;
use super::lane_control_result::LaneControlResult;
use super::manager_lane_client::ManagerLaneClient;
use super::manager_lane_keep_alive::ManagerLaneKeepAlive;
use crate::api_payloads::{encode_sorted, ControlResult};
use crate::http_read_api::ControlResponse;

#[derive(Deserialize)]
struct LaneSetupRequest {
    code: String,
    password: String,
}

#[derive(Deserialize)]
struct LaneConnectRequest {
    password: String,
}

/// Run one manager-lane verb on `client`. A malformed body is refused as
/// `invalid_request`; the reply never carries any part of the body, only the check's
/// outcome. `status` ignores the body; any other path is the unknown-verb result. Each
/// verb runs as a check, recorded on `keep_alive` before the reply, which re-arms the
/// automatic check from it by the policy that judges the automatic check, so a `finish`
/// that failed before the server signature checked stops it; a refused body or an unknown
/// verb records nothing. Both gated surfaces (HTTP and the UDS channel) reach
/// this through `HttpReadApi::apply_control`.
pub fn apply_lane_control(
    path: &str,
    body: &[u8],
    client: &ManagerLaneClient,
    keep_alive: Option<&ManagerLaneKeepAlive>,
) -> ControlResponse {
    let check = match path {
        "/api/control/lane/setup" => match decode_json_object::<LaneSetupRequest>(body) {
            Some(request) => client.set_up_check(&request.code, &request.password),
            None => return respond(&LaneControlResult::invalid_request()),
        },
        "/api/control/lane/connect" => match decode_json_object::<LaneConnectRequest>(body) {
            Some(request) => client.connect_check(&request.password),
            None => return respond(&LaneControlResult::invalid_request()),
        },
        "/api/control/lane/status" => client.user_check(),
        _ => return ControlResponse::of_control(&ControlResult::new(false, "unknown control verb")),
    };
    let result = LaneControlResult::from_outcome(&check.outcome);
    if let Some(keep_alive) = keep_alive {
        keep_alive.record_user_check(check);
    }
    respond(&result)
}

/// The sorted-key JSON body, `ok` taken from the result. An encode failure gives the same
/// body `ControlResponse` gives for one.
fn respond(result: &LaneControlResult) -> ControlResponse {
    match encode_sorted(result) {
        Ok(json) => ControlResponse { ok: result.ok, json },
        Err(_) => ControlResponse::of_control(&ControlResult::new(false, "encode")),
    }
}
