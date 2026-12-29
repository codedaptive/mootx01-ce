//! `ManagerLaneGate::authenticate`: checks a request's session token.
//! Nothing here logs or writes a token.

use super::constant_time_equal::constant_time_equal;
use super::manager_lane_gate::ManagerLaneGate;
use super::manager_lane_refusal::ManagerLaneRefusal;
use super::sha256::sha256;

impl ManagerLaneGate {
    /// No token or an empty one refuses `TokenMissing`; a token that is
    /// unknown, unused for more than `TOKEN_IDLE_SECONDS` or issued more than
    /// `TOKEN_LIFETIME_SECONDS` ago refuses `TokenInvalid`, and expired tokens
    /// are dropped. A live token's last use becomes now. Never throttled and
    /// never counted.
    pub fn authenticate(&self, token: Option<&str>) -> Result<(), ManagerLaneRefusal> {
        let token = token.filter(|token| !token.is_empty()).ok_or(ManagerLaneRefusal::TokenMissing)?;
        let now = (self.clock)();
        let hash = sha256(token.as_bytes());
        let mut state = self.lock();
        state.tokens.retain(|live| live.is_live(now));
        let live = state
            .tokens
            .iter_mut()
            .find(|live| constant_time_equal(&live.hash, &hash))
            .ok_or(ManagerLaneRefusal::TokenInvalid)?;
        live.last_used = now;
        Ok(())
    }
}

#[cfg(test)] #[path = "authenticate_tests.rs"] mod tests;
