//! `ManagerLaneRouter`'s open routes: setup and the SCRAM exchange, the
//! routes that take no token. Nothing here logs a body, code, nonce, proof,
//! key or token.
//!
//! No test file of its own: these are private steps of `route`;
//! manager_lane_router_tests.rs drives each through it.

use super::exact_integer::exact_integer;
use super::exact_json_fields::exact_json_fields;
use super::lane_http_request::LaneHttpRequest;
use super::lane_http_response::LaneHttpResponse;
use super::manager_lane_router::ManagerLaneRouter;
use super::refusal_response::refusal_response;
use crate::community::decode_base64::decode_base64;
use serde_json::{json, Map, Value};

impl ManagerLaneRouter {
    /// The answer for a route that takes no token, or `None` for any other
    /// request.
    pub(super) fn open_route(&self, request: &LaneHttpRequest) -> Option<LaneHttpResponse> {
        if request.method != "POST" {
            return None;
        }
        match request.path.as_str() {
            Self::SETUP_PATH => Some(self.setup(&request.body)),
            Self::AUTH_START_PATH => Some(self.start_exchange(&request.body)),
            Self::AUTH_FINISH_PATH => Some(self.finish_exchange(&request.body)),
            _ => None,
        }
    }

    /// `POST /manager/setup` with a body of exactly `code` (a string),
    /// `salt`, `storedKey` and `serverKey` (standard base64 strings) and
    /// `iterations` (an integer), else 400 `bad_request`. The sizes and the
    /// count are the gate's to check. 204 with no body when stored.
    fn setup(&self, body: &[u8]) -> LaneHttpResponse {
        let parsed = exact_json_fields(body, &["code", "salt", "iterations", "storedKey", "serverKey"]).and_then(|fields| {
            Some((
                fields.get("code")?.as_str()?.to_owned(),
                base64_field(&fields, "salt")?,
                exact_integer(fields.get("iterations")?)?,
                base64_field(&fields, "storedKey")?,
                base64_field(&fields, "serverKey")?,
            ))
        });
        let Some((code, salt, iterations, stored_key, server_key)) = parsed else {
            return LaneHttpResponse::error(400, "bad_request");
        };
        self.gate
            .set_verifier(Some(&code), &salt, iterations, &stored_key, &server_key)
            .map_or_else(refusal_response, |()| LaneHttpResponse::empty(204))
    }

    /// `POST /manager/auth/start` with a body of exactly `clientFirst`, a
    /// string, else 400 `bad_request`. 200 with `exchange` and `serverFirst`.
    fn start_exchange(&self, body: &[u8]) -> LaneHttpResponse {
        let Some([client_first]) = string_fields(body, ["clientFirst"]) else {
            return LaneHttpResponse::error(400, "bad_request");
        };
        self.gate.start_exchange(&client_first).map_or_else(refusal_response, |first| {
            ok(json!({"exchange": first.exchange, "serverFirst": first.server_first}))
        })
    }

    /// `POST /manager/auth/finish` with a body of exactly `exchange` and
    /// `clientFinal`, both strings, else 400 `bad_request`. 200 with
    /// `serverFinal`, `token` and `expiresIn`.
    fn finish_exchange(&self, body: &[u8]) -> LaneHttpResponse {
        let Some([exchange, client_final]) = string_fields(body, ["exchange", "clientFinal"]) else {
            return LaneHttpResponse::error(400, "bad_request");
        };
        self.gate.finish_exchange(&exchange, &client_final).map_or_else(refusal_response, |done| {
            ok(json!({"serverFinal": done.server_final, "token": done.token, "expiresIn": done.expires_in}))
        })
    }
}

/// The body's string fields when it is an object of exactly `names`, each a string.
fn string_fields<const N: usize>(body: &[u8], names: [&str; N]) -> Option<[String; N]> {
    let fields = exact_json_fields(body, &names)?;
    let values = names.iter().map(|name| fields.get(*name)?.as_str().map(str::to_owned)).collect::<Option<Vec<_>>>()?;
    values.try_into().ok()
}

/// The bytes of a standard base64 string field, or `None`.
fn base64_field(fields: &Map<String, Value>, name: &str) -> Option<Vec<u8>> {
    decode_base64(fields.get(name)?.as_str()?)
}

/// A 200 JSON object, or 503 `unavailable` when it cannot be encoded.
fn ok(fields: Value) -> LaneHttpResponse {
    serde_json::to_vec(&fields)
        .map_or_else(|_| LaneHttpResponse::error(503, "unavailable"), |body| LaneHttpResponse::json(200, body))
}
