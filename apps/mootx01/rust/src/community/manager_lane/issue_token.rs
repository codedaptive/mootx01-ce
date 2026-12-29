//! `ManagerLaneGate::issue_token`: a new session token. A token is kept only
//! as its SHA-256; nothing here logs or writes a token.

use super::gate_state::GateState;
use super::live_token::LiveToken;
use super::manager_lane_gate::ManagerLaneGate;
use super::manager_lane_refusal::ManagerLaneRefusal;
use super::sha256::sha256;
use crate::community::encode_base64::encode_base64url;
use std::time::SystemTime;

impl ManagerLaneGate {
    /// A new token, base64url of `TOKEN_BYTES` random bytes, kept in `state`
    /// as its SHA-256 after dropping expired tokens and, at
    /// `MAXIMUM_LIVE_TOKENS`, the oldest. A short draw refuses `Unavailable`.
    pub(super) fn issue_token(&self, state: &mut GateState, now: SystemTime) -> Result<String, ManagerLaneRefusal> {
        let token = encode_base64url(&self.draw(Self::TOKEN_BYTES)?);
        state.tokens.retain(|live| live.is_live(now));
        if state.tokens.len() >= Self::MAXIMUM_LIVE_TOKENS {
            state.tokens.remove(0);
        }
        state.tokens.push(LiveToken { hash: sha256(token.as_bytes()), issued_at: now, last_used: now });
        Ok(token)
    }
}

#[cfg(test)] #[path = "issue_token_tests.rs"] mod tests;
