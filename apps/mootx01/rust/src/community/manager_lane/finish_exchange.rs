//! `ManagerLaneGate::finish_exchange`: the second step of the SCRAM-SHA-256
//! exchange, which checks the proof and issues a token. Nothing here logs a
//! nonce, proof, key or token.

use super::manager_lane_gate::ManagerLaneGate;
use super::manager_lane_refusal::ManagerLaneRefusal;
use super::manager_lane_verifier::ManagerLaneVerifier;
use super::server_final::ServerFinal;
use super::server_signature::server_signature;
use super::verify_proof::verify_proof;
use crate::community::decode_base64::decode_base64;
use crate::community::encode_base64::encode_base64;

impl ManagerLaneGate {
    /// Finishes `exchange` with `client_final`, exactly
    /// `c=biws,r=<combined nonce>,p=<base64 proof of 32 bytes>`.
    ///
    /// Checks in order: a lockout refuses `Throttled` and leaves the exchange
    /// open; the exchange is then taken and removed, whatever follows, and an
    /// unknown or lapsed one refuses `ExchangeInvalid`; a `client_final` out
    /// of form refuses `ExchangeMalformed`; a failing server signature
    /// refuses `Unavailable`, uncounted; a proof that does not verify
    /// refuses `ProofWrong`, the only counted refusal here; a short random
    /// draw for the token refuses `Unavailable`. On success a token is issued
    /// and the throttle resets.
    pub fn finish_exchange(&self, exchange: &str, client_final: &str) -> Result<ServerFinal, ManagerLaneRefusal> {
        let now = (self.clock)();
        let mut state = self.lock();
        Self::refuse_if_throttled(&state.throttle, now)?;
        let index = state
            .exchanges
            .iter()
            .position(|open| open.id == exchange)
            .ok_or(ManagerLaneRefusal::ExchangeInvalid)?;
        let open = state.exchanges.remove(index);
        if now >= open.expires_at {
            return Err(ManagerLaneRefusal::ExchangeInvalid);
        }
        let without_proof = format!("c=biws,r={}", open.nonce);
        let proof = client_final
            .strip_prefix(without_proof.as_str())
            .and_then(|rest| rest.strip_prefix(",p="))
            .and_then(decode_base64)
            .filter(|proof| proof.len() == ManagerLaneVerifier::KEY_BYTES)
            .ok_or(ManagerLaneRefusal::ExchangeMalformed)?;
        let auth_message = format!("{},{},{without_proof}", open.client_first_bare, open.server_first);
        // The signature is computed before the proof is checked, so a failing
        // HMAC refuses `Unavailable` and is never counted as a wrong proof.
        let signature = server_signature(&open.verifier.server_key, auth_message.as_bytes())
            .ok_or(ManagerLaneRefusal::Unavailable)?;
        if !verify_proof(&proof, &open.verifier.stored_key, auth_message.as_bytes()) {
            state.throttle.record_failure(now);
            return Err(ManagerLaneRefusal::ProofWrong);
        }
        let token = self.issue_token(&mut state, now)?;
        state.throttle.record_success();
        Ok(ServerFinal {
            server_final: format!("v={}", encode_base64(&signature)),
            token,
            expires_in: Self::TOKEN_IDLE_SECONDS,
        })
    }
}

#[cfg(test)] #[path = "finish_exchange_tests.rs"] mod tests;
