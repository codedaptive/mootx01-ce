//! `HttpReadApi`'s JSON reply helpers: a payload builder's 200, an encode, and the 500.

use super::server::HttpReadApi;
use crate::api_payloads::encode_sorted;
use crate::manager::MootManager;

impl HttpReadApi {
    /// Build a 200 JSON response from a fallible payload builder against the
    /// manager, mapping failures to 500.
    pub(super) fn json_response<T, F>(&self, build: F) -> (u16, String, Vec<u8>)
    where
        T: serde::Serialize,
        F: FnOnce(&MootManager) -> Result<T, String>,
    {
        let result = {
            let guard = self.manager.lock().unwrap();
            build(&guard)
        };
        match result {
            Ok(value) => self.encode_ok(&value),
            Err(reason) => self.internal_error(&reason),
        }
    }

    pub(super) fn encode_ok<T: serde::Serialize>(&self, value: &T) -> (u16, String, Vec<u8>) {
        match encode_sorted(value) {
            Ok(body) => (200, "application/json".to_string(), body),
            Err(e) => self.internal_error(&format!("{e}")),
        }
    }

    pub(super) fn internal_error(&self, _reason: &str) -> (u16, String, Vec<u8>) {
        (
            500,
            "application/json".to_string(),
            br#"{"error":"internal"}"#.to_vec(),
        )
    }
}
