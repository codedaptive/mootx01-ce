//! `SetupControlRouter`: routes one request on the setup-control port, the
//! loopback port where a same-user process asks the daemon for a setup
//! window by proving it can read the daemon's owner-only challenge file.
//! It takes no token and issues none. Nothing here logs a challenge, a code
//! or a request body.

use super::exact_json_fields::exact_json_fields;
use super::front_refusal::front_refusal;
use super::lane_http_request::LaneHttpRequest;
use super::lane_http_response::LaneHttpResponse;
use super::manager_lane_gate::ManagerLaneGate;
use super::refusal_response::refusal_response;
use super::setup_challenge::SetupChallenge;
use serde::Deserialize;
use serde_json::json;
use std::sync::Arc;
use std::time::SystemTime;

/// Answers the challenge and open routes through the challenge state and
/// the gate.
pub struct SetupControlRouter {
    challenge: Arc<SetupChallenge>,
    gate: Arc<ManagerLaneGate>,
    clock: Arc<dyn Fn() -> SystemTime + Send + Sync>,
}

/// The open body: exactly one string field. The derive refuses a repeated
/// `challenge` key, which a JSON object map would keep as its last value.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OpenBody {
    challenge: String,
}

impl SetupControlRouter {
    pub const CHALLENGE_PATH: &'static str = "/manager/setup-window/challenge";
    pub const OPEN_PATH: &'static str = "/manager/setup-window/open";

    pub fn new(
        challenge: Arc<SetupChallenge>,
        gate: Arc<ManagerLaneGate>,
        clock: Arc<dyn Fn() -> SystemTime + Send + Sync>,
    ) -> Self {
        Self { challenge, gate, clock }
    }

    /// The lane router's front checks first (`front_refusal`: any `Origin`
    /// 403 `forbidden_origin`, a present non-loopback Host 421
    /// `misdirected_request`, a truncated body 413 `payload_too_large`). Then
    /// `POST` of the two paths; another method on them is 405
    /// `method_not_allowed`, and every other path 404 `not_found`, whatever
    /// its method or token.
    pub fn route(&self, request: &LaneHttpRequest) -> LaneHttpResponse {
        if let Some(refusal) = front_refusal(request) {
            return refusal;
        }
        match (request.path.as_str(), request.method.as_str()) {
            (Self::CHALLENGE_PATH, "POST") => self.issue(&request.body),
            (Self::OPEN_PATH, "POST") => self.open(&request.body),
            (Self::CHALLENGE_PATH | Self::OPEN_PATH, _) => LaneHttpResponse::error(405, "method_not_allowed"),
            _ => LaneHttpResponse::error(404, "not_found"),
        }
    }

    /// `POST /manager/setup-window/challenge` with an empty body, else 400
    /// `bad_request`. Writes a fresh challenge file and answers 204 with no
    /// body: the value is learned only by reading the file. 503
    /// `unavailable` when the draw is short or the write fails.
    fn issue(&self, body: &[u8]) -> LaneHttpResponse {
        if !body.is_empty() {
            return LaneHttpResponse::error(400, "bad_request");
        }
        self.challenge.issue((self.clock)()).map_or_else(refusal_response, |()| LaneHttpResponse::empty(204))
    }

    /// `POST /manager/setup-window/open` with a body of exactly
    /// `{"challenge": "<string>"}`. The held challenge is consumed on every
    /// path, a malformed body included, before anything is answered. 400
    /// `bad_request` for a malformed body; 403 `setup_refused` when no
    /// challenge is held, it lapsed, or the value differs; else the gate
    /// opens its setup window and the answer is 200 `{"code": "<code>"}`,
    /// or 503 `unavailable` on a short draw.
    fn open(&self, body: &[u8]) -> LaneHttpResponse {
        let presented = exact_json_fields(body, &["challenge"])
            .and_then(|_| serde_json::from_slice::<OpenBody>(body).ok())
            .map(|open| open.challenge);
        let accepted = self.challenge.take(presented.as_deref().unwrap_or_default(), (self.clock)());
        if presented.is_none() {
            return LaneHttpResponse::error(400, "bad_request");
        }
        if !accepted {
            return LaneHttpResponse::error(403, "setup_refused");
        }
        self.gate.open_setup_window().map_or_else(refusal_response, |code| {
            serde_json::to_vec(&json!({ "code": code }))
                .map_or_else(|_| LaneHttpResponse::error(503, "unavailable"), |body| LaneHttpResponse::json(200, body))
        })
    }
}
