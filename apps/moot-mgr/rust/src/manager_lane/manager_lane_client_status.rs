//! `ManagerLaneClient::status` and the exchange it and `set_up` run (S-573, S-577; M-1,
//! MOOTX01_CLI_SPEC §5.23); the exchange follows Swift's `exchangeAndPing`.

use std::sync::Arc;

use super::manager_lane_client::ManagerLaneClient;
use super::manager_lane_client_token::HeldToken;
use super::manager_lane_credential::ManagerLaneCredential;
use super::manager_lane_error::ManagerLaneError;
use super::manager_lane_outcome::ManagerLaneOutcome;
use super::manager_lane_step::ManagerLaneStep;

impl ManagerLaneClient {
    /// `status_reporting` with no one told the steps, for tests only: the module's unit tests
    /// and the integration program, which runs it on its own threads. It exists only under the
    /// `test-support` feature, which the crate's self dev-dependency turns on for every test
    /// build. Product code goes through `check` or `user_check`, which run `status_reporting`
    /// under the lane mutex (`on_lane`).
    #[cfg(feature = "test-support")]
    pub fn status(&self) -> ManagerLaneOutcome {
        self.status_reporting(&mut |_| {})
    }

    /// Module-private. With no credential it asks for the password, reading no port and sending nothing.
    /// With a token held for the lane's current port it pings with it there, and keeps it only
    /// when the ping succeeds: any ping failure clears that token, if it is still the one held
    /// and the epoch has not moved (S-577). A 401 `token_invalid` then runs exactly one
    /// exchange; every other ping failure is returned, and the next status runs the exchange.
    /// With no token: the exchange on the current port, then a ping with its token. A failure that drops the credential drops the credential and token only
    /// while the credential is still the one this status used and the epoch has not moved,
    /// so a status in flight never drops what a concurrent setup or connect just stored
    /// (only the tests' `status` can overlap one; product callers run under `on_lane`).
    ///
    /// `reached` is told each step before its request is sent; `Ping` comes only with a
    /// verified token in hand.
    pub(super) fn status_reporting(&self, reached: &mut dyn FnMut(ManagerLaneStep)) -> ManagerLaneOutcome {
        let (held, mut epoch) = {
            let state = self.lock();
            let Some(held) = state.credential.clone() else {
                return ManagerLaneOutcome::NeedsPassword;
            };
            (held, state.port_epoch)
        };
        match self.status_steps(&held, &mut epoch, reached) {
            Ok(()) => ManagerLaneOutcome::Connected,
            Err(error) => {
                let mut state = self.lock();
                if error.drops_credential() && state.holds(&held) && state.port_epoch == epoch {
                    state.drop_all();
                }
                ManagerLaneOutcome::Failed(error)
            }
        }
    }

    fn status_steps(
        &self,
        held: &Arc<ManagerLaneCredential>,
        epoch: &mut u64,
        reached: &mut dyn FnMut(ManagerLaneStep),
    ) -> Result<(), ManagerLaneError> {
        let port;
        (port, *epoch) = self.lane_port()?;
        let used = self.lock().token.clone().filter(|token| token.port == port);
        if let Some(used) = used {
            reached(ManagerLaneStep::Ping);
            let Err(error) = self.ping(port, &used.value) else {
                return Ok(());
            };
            self.lock().clear_token_if_still(&used, *epoch);
            if !is_token_invalid(&error) {
                return Err(error);
            }
        }
        self.exchange_and_ping(port, *epoch, held, reached)
    }

    /// One exchange with held keys, then a ping with that exchange's token. A daemon whose
    /// verifier salt or count differs is not the one the keys were derived for: no proof is
    /// sent. The token is held, bound to `port`, only once its server signature checks, only
    /// while `held` is still the credential, and only while the epoch is still `epoch`. If
    /// the epoch moved during the exchange, its token is neither held nor pinged and the
    /// exchange fails `Unreachable`. Any failure of the ping on that token (a malformed 200,
    /// a refusal, a throttle, `Unreachable`, `token_invalid`) clears it if it is still the
    /// one held and the epoch has not moved, so a newer token is kept; the error
    /// is returned with no retry. The caller applies its credential rule on any failure.
    /// These guards matter only if two actions overlap; the lane mutex (`on_lane`) stops
    /// that for product callers, so only the unit tests, through `status`, reach them.
    pub(super) fn exchange_and_ping(
        &self,
        port: u16,
        epoch: u64,
        held: &ManagerLaneCredential,
        reached: &mut dyn FnMut(ManagerLaneStep),
    ) -> Result<(), ManagerLaneError> {
        reached(ManagerLaneStep::Start);
        let started = self.start(port)?;
        if started.server_first.salt != held.salt || started.server_first.iterations != u64::from(held.iterations) {
            return Err(ManagerLaneError::CredentialStale);
        }
        reached(ManagerLaneStep::Finish);
        let fresh = HeldToken { value: self.finish(port, &started, &held.keys)?, port };
        {
            let mut state = self.lock();
            if state.port_epoch != epoch {
                return Err(ManagerLaneError::Unreachable);
            }
            if state.holds(held) {
                state.token = Some(fresh.clone());
            }
        }
        reached(ManagerLaneStep::Ping);
        self.ping(port, &fresh.value).inspect_err(|_| self.lock().clear_token_if_still(&fresh, epoch))
    }
}

/// The daemon's 401 `token_invalid` refusal of a session token.
fn is_token_invalid(error: &ManagerLaneError) -> bool {
    matches!(error, ManagerLaneError::Refused { status: 401, code: Some(code) } if code == "token_invalid")
}
