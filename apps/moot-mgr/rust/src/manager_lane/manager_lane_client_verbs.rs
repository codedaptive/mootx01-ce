//! `ManagerLaneClient`'s setup and connect verbs (S-527, S-573), each with a step-reporting
//! form (`set_up_reporting`, `connect_reporting`) that `set_up_check` and `connect_check` run,
//! as Swift's `setUp(code:password:reached:)` and `connect(password:reached:)`.

use std::sync::Arc;

use unicode_normalization::UnicodeNormalization;
use unicode_segmentation::UnicodeSegmentation;

use super::manager_lane_client::ManagerLaneClient;
use super::manager_lane_client_token::HeldToken;
use super::manager_lane_credential::ManagerLaneCredential;
use super::manager_lane_error::ManagerLaneError;
use super::manager_lane_keys::ManagerLaneKeys;
use super::manager_lane_outcome::ManagerLaneOutcome;
use super::manager_lane_step::ManagerLaneStep;
use super::manager_lane_wire::ManagerLaneWire;
use super::scram_constants::{ITERATIONS, MINIMUM_PASSWORD_LENGTH, SALT_BYTE_COUNT};

impl ManagerLaneClient {
    /// The user's setup verb: `set_up_check`'s outcome.
    pub fn set_up(&self, code: &str, password: &str) -> ManagerLaneOutcome {
        self.set_up_check(code, password).outcome
    }

    /// The user's connect verb: `connect_check`'s outcome.
    pub fn connect(&self, password: &str) -> ManagerLaneOutcome {
        self.connect_check(password).outcome
    }

    /// First connect or reset: refuse a short password before reading the port or deriving,
    /// send the verifier derived from it with the setup code, hold the keys once setup
    /// answers 204 (and drop any token held for the old ones), then prove the daemon with
    /// one exchange and ping. `reached` is told each step of the exchange and ping before its
    /// request is sent; the setup request is not a lane step and is not reported. Its caller
    /// holds the lane mutex (`on_lane`).
    pub(super) fn set_up_reporting(&self, code: &str, password: &str, reached: &mut dyn FnMut(ManagerLaneStep)) -> ManagerLaneOutcome {
        let normalized = normalize(password);
        if normalized.graphemes(true).count() < MINIMUM_PASSWORD_LENGTH {
            return self.failed(ManagerLaneError::PasswordTooShort);
        }
        match self.set_up_steps(code, &normalized, reached) {
            Ok(()) => ManagerLaneOutcome::Connected,
            Err(error) => self.failed(error),
        }
    }

    /// Connect with the password: the keys are derived with the daemon's salt and count. The
    /// keys are held once the daemon's signature checks and the ping with the exchange's
    /// token answers; the token, bound to this port, only if no other action has read
    /// another port or found none since this one read its port. `reached` is told each step
    /// (start, finish, ping) before its request is sent. Its caller holds the lane mutex
    /// (`on_lane`).
    pub(super) fn connect_reporting(&self, password: &str, reached: &mut dyn FnMut(ManagerLaneStep)) -> ManagerLaneOutcome {
        match self.connect_steps(&normalize(password), reached) {
            Ok(()) => ManagerLaneOutcome::Connected,
            Err(error) => self.failed(error),
        }
    }

    fn set_up_steps(&self, code: &str, normalized: &str, reached: &mut dyn FnMut(ManagerLaneStep)) -> Result<(), ManagerLaneError> {
        let (port, epoch) = self.lane_port()?;
        let salt = self.random(SALT_BYTE_COUNT)?;
        let salted = (self.derive_salted_password)(normalized, &salt, ITERATIONS).ok_or(ManagerLaneError::Unavailable)?;
        let derived = ManagerLaneCredential { salt, iterations: ITERATIONS, keys: ManagerLaneKeys::from_salted_password(&salted) };
        ManagerLaneWire::check_setup(&self.send(&ManagerLaneWire::setup_request(port, code, &derived))?)?;
        let derived = Arc::new(derived);
        {
            let mut state = self.lock();
            state.credential = Some(Arc::clone(&derived));
            state.token = None;
        }
        self.exchange_and_ping(port, epoch, &derived, reached)
    }

    fn connect_steps(&self, normalized: &str, reached: &mut dyn FnMut(ManagerLaneStep)) -> Result<(), ManagerLaneError> {
        let (port, epoch) = self.lane_port()?;
        reached(ManagerLaneStep::Start);
        let started = self.start(port)?;
        // `start` has passed the policy check, so the daemon's count is `ITERATIONS`.
        let salted = (self.derive_salted_password)(normalized, &started.server_first.salt, ITERATIONS)
            .ok_or(ManagerLaneError::Unavailable)?;
        let keys = ManagerLaneKeys::from_salted_password(&salted);
        reached(ManagerLaneStep::Finish);
        let fresh = self.finish(port, &started, &keys)?;
        reached(ManagerLaneStep::Ping);
        self.ping(port, &fresh)?;
        let mut state = self.lock();
        state.credential = Some(Arc::new(ManagerLaneCredential { salt: started.server_first.salt, iterations: ITERATIONS, keys }));
        if state.port_epoch == epoch {
            state.token = Some(HeldToken { value: fresh, port });
        }
        Ok(())
    }
}

/// The lane's Normalize(password): the NFC form (§5.6), not SASLprep.
fn normalize(password: &str) -> String {
    password.nfc().collect()
}
