//! `ManagerLaneGate::set_verifier`: stores a verifier through the open setup
//! window (first set and reset). Nothing here logs or writes the code.

use super::constant_time_equal::constant_time_equal;
use super::gate_state::GateState;
use super::manager_lane_gate::ManagerLaneGate;
use super::manager_lane_refusal::ManagerLaneRefusal;
use super::manager_lane_verifier::ManagerLaneVerifier;
use super::setup_max_wrong_codes::SETUP_MAX_WRONG_CODES;
use super::setup_window_seconds::SETUP_WINDOW_SECONDS;
use std::time::{Duration, SystemTime};

impl ManagerLaneGate {
    /// Checks in order: a lockout refuses `Throttled`, uncounted; no open,
    /// unexpired window refuses `NoSetupWindow`, counted; no code or a wrong
    /// code refuses `SetupCodeWrong`, counted, and the window's 5th wrong code
    /// closes it; an iteration count other than the gate's, a salt that is
    /// not 16 bytes or a key that is not 32 bytes refuses `VerifierMalformed`,
    /// uncounted, leaving the window open. Then the window closes and the
    /// verifier is saved with the lock released; a store error refuses
    /// `Unavailable` and the code is used up, so the owner opens a new
    /// window. After the save every token and open exchange is dropped, the
    /// generation advances, and the throttle resets.
    pub fn set_verifier(
        &self,
        code: Option<&str>,
        salt: &[u8],
        iterations: i64,
        stored_key: &[u8],
        server_key: &[u8],
    ) -> Result<(), ManagerLaneRefusal> {
        let now = (self.clock)();
        {
            let mut state = self.lock();
            Self::refuse_if_throttled(&state.throttle, now)?;
            check_setup_code(&mut state, code, now)?;
            if iterations != i64::from(self.iterations)
                || salt.len() != ManagerLaneVerifier::SALT_BYTES
                || stored_key.len() != ManagerLaneVerifier::KEY_BYTES
                || server_key.len() != ManagerLaneVerifier::KEY_BYTES
            {
                return Err(ManagerLaneRefusal::VerifierMalformed);
            }
            // Closed before the save, which runs unlocked: an open window
            // would let two concurrent sets both use one code.
            state.window = None;
        }
        self.store
            .save(ManagerLaneVerifier {
                algorithm: ManagerLaneVerifier::ALGORITHM.into(),
                iterations,
                salt: salt.to_vec(),
                stored_key: stored_key.to_vec(),
                server_key: server_key.to_vec(),
            })
            .map_err(|_| ManagerLaneRefusal::Unavailable)?;
        let mut state = self.lock();
        state.tokens.clear();
        state.exchanges.clear();
        state.generation += 1;
        state.throttle.record_success();
        Ok(())
    }
}

/// No open, unexpired window refuses `NoSetupWindow`; no code or a wrong code
/// refuses `SetupCodeWrong`. Both are counted.
fn check_setup_code(state: &mut GateState, code: Option<&str>, now: SystemTime) -> Result<(), ManagerLaneRefusal> {
    let Some(window) = state
        .window
        .as_mut()
        .filter(|open| now < open.opened_at + Duration::from_secs(SETUP_WINDOW_SECONDS))
    else {
        state.window = None;
        state.throttle.record_failure(now);
        return Err(ManagerLaneRefusal::NoSetupWindow);
    };
    if code.is_some_and(|code| constant_time_equal(code.as_bytes(), window.code.as_bytes())) {
        return Ok(());
    }
    window.wrong_codes += 1;
    if window.wrong_codes >= SETUP_MAX_WRONG_CODES {
        state.window = None;
    }
    state.throttle.record_failure(now);
    Err(ManagerLaneRefusal::SetupCodeWrong)
}

#[cfg(test)] #[path = "set_verifier_tests.rs"] mod tests;
