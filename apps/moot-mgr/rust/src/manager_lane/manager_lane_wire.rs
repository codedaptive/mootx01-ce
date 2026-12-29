//! The manager lane's request framing (MOOTX01_CLI_INTERFACE §5.6), kept here only. The
//! reply parsers are in `manager_lane_wire_parsers.rs` and the refusal table in
//! `manager_lane_wire_refusal.rs`.

use base64::{engine::general_purpose::STANDARD, Engine};
use serde::Serialize;

use super::manager_lane_credential::ManagerLaneCredential;
use super::manager_lane_http_request::ManagerLaneHttpRequest;

/// The namespace for the lane's request builders and reply parsers; it has no values.
pub(crate) enum ManagerLaneWire {}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SetupBody<'a> {
    code: &'a str,
    salt: String,
    iterations: u32,
    stored_key: String,
    server_key: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct StartBody<'a> {
    client_first: &'a str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct FinishBody<'a> {
    exchange: &'a str,
    client_final: &'a str,
}

#[derive(Serialize)]
struct PingBody {
    jsonrpc: &'static str,
    id: u8,
    method: &'static str,
}

impl ManagerLaneWire {
    /// The setup call carries the derived verifier with the code, never the password,
    /// ClientKey or SaltedPassword (S-527 item 2).
    pub(crate) fn setup_request(port: u16, code: &str, credential: &ManagerLaneCredential) -> ManagerLaneHttpRequest {
        request(port, "/manager/setup", None, &SetupBody {
            code,
            salt: STANDARD.encode(&credential.salt),
            iterations: credential.iterations,
            stored_key: STANDARD.encode(credential.keys.stored_key),
            server_key: STANDARD.encode(credential.keys.server_key),
        })
    }

    pub(crate) fn start_request(port: u16, client_first: &str) -> ManagerLaneHttpRequest {
        request(port, "/manager/auth/start", None, &StartBody { client_first })
    }

    pub(crate) fn finish_request(port: u16, exchange: &str, client_final: &str) -> ManagerLaneHttpRequest {
        request(port, "/manager/auth/finish", None, &FinishBody { exchange, client_final })
    }

    /// The only request that carries a token.
    pub(crate) fn ping_request(port: u16, token: &str) -> ManagerLaneHttpRequest {
        request(port, "/mcp", Some(token), &PingBody { jsonrpc: "2.0", id: 1, method: "ping" })
    }
}

/// JSON with `Content-Type` and `Connection: close`, and `Authorization: Bearer` only when
/// a token is given. Never an `Origin`.
fn request(port: u16, path: &str, token: Option<&str>, body: &impl Serialize) -> ManagerLaneHttpRequest {
    let mut headers = vec![
        ("Content-Type".to_owned(), "application/json".to_owned()),
        ("Connection".to_owned(), "close".to_owned()),
    ];
    if let Some(token) = token {
        headers.push(("Authorization".to_owned(), format!("Bearer {token}")));
    }
    // The bodies are fixed-shape structs of strings and integers, so they always encode.
    let body = serde_json::to_vec(body).unwrap_or_default();
    ManagerLaneHttpRequest { port, path: path.to_owned(), headers, body }
}
