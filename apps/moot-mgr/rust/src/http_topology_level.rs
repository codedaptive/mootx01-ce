//! `HttpReadApi::topology_level_response`: the `GET /api/graph?level=wings|wing|room` reply.

use super::{err_string, HttpReadApi};

impl HttpReadApi {
    /// The v4 level named by `level`, which the route has already found present and not
    /// "full". A level other than "wings", "wing" or "room" is 400
    /// `{"error":"unknown topology level"}`; "wing" or "room" with an absent or empty
    /// `focus` is 400 `{"error":"topology focus required"}`. A store read failure is 500.
    pub(super) fn topology_level_response(
        &self,
        level: &str,
        focus: Option<&str>,
        estate: Option<&str>,
    ) -> (u16, String, Vec<u8>) {
        let level = match level {
            "wings" => "wings",
            "wing" => "wing",
            "room" => "room",
            _ => return bad_request(br#"{"error":"unknown topology level"}"#),
        };
        let focus = focus.filter(|focus| !focus.is_empty());
        if level != "wings" && focus.is_none() {
            return bad_request(br#"{"error":"topology focus required"}"#);
        }
        self.json_response(|m| m.topology_level_payload(level, focus, estate).map_err(err_string))
    }
}

fn bad_request(body: &[u8]) -> (u16, String, Vec<u8>) {
    (400, "application/json".to_string(), body.to_vec())
}
