//! The manager lane's reply parsers (MOOTX01_CLI_INTERFACE §5.6): `ManagerLaneWire`'s
//! success checks. A non-success status goes to `ManagerLaneWire::refusal`.

use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::{Map, Value};

use super::decode_json_object::decode_json_object;
use super::manager_lane_error::ManagerLaneError;
use super::manager_lane_http_response::ManagerLaneHttpResponse;
use super::manager_lane_wire::ManagerLaneWire;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct StartReply {
    exchange: String,
    server_first: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FinishReply {
    server_final: String,
    token: String,
}

impl ManagerLaneWire {
    /// Setup answers 204.
    pub(crate) fn check_setup(response: &ManagerLaneHttpResponse) -> Result<(), ManagerLaneError> {
        if response.status != 204 {
            return Err(Self::refusal(response));
        }
        Ok(())
    }

    /// The exchange id and the server-first message.
    pub(crate) fn parse_start(response: &ManagerLaneHttpResponse) -> Result<(String, String), ManagerLaneError> {
        let reply: StartReply = decode_ok(response)?;
        Ok((reply.exchange, reply.server_first))
    }

    /// The server-final message and the session token. `expiresIn` is not read.
    pub(crate) fn parse_finish(response: &ManagerLaneHttpResponse) -> Result<(String, String), ManagerLaneError> {
        let reply: FinishReply = decode_ok(response)?;
        Ok((reply.server_final, reply.token))
    }

    /// The ping answers 200 with a JSON-RPC object carrying `result`.
    pub(crate) fn check_ping(response: &ManagerLaneHttpResponse) -> Result<(), ManagerLaneError> {
        if response.status != 200 {
            return Err(Self::refusal(response));
        }
        match serde_json::from_slice::<Map<String, Value>>(&response.body) {
            Ok(object) if object.contains_key("result") => Ok(()),
            _ => Err(ManagerLaneError::BadResponse),
        }
    }
}

/// A 200 whose body is the reply object; any other status is the refusal it maps to.
fn decode_ok<T: DeserializeOwned>(response: &ManagerLaneHttpResponse) -> Result<T, ManagerLaneError> {
    if response.status != 200 {
        return Err(ManagerLaneWire::refusal(response));
    }
    decode_json_object(&response.body).ok_or(ManagerLaneError::BadResponse)
}
