//! What `ManagerLaneClient` holds between actions: the credential, the verified session
//! token, and the port epoch that keeps a token to the port it was verified on (S-573;
//! M-1, MOOTX01_CLI_SPEC §5.23). The client locks it to read or write it and across the
//! port-file read, so a read and its epoch update are one step; never across a lane request or
//! the PBKDF2 derive, so a later action can change it while an earlier one waits on the lane.
//! Each action re-reads it after each request.

use std::sync::Arc;

use super::manager_lane_client_token::HeldToken;
use super::manager_lane_credential::ManagerLaneCredential;

/// The client's state. Every field is replaced whole.
#[derive(Default)]
pub(super) struct LaneClientState {
    pub(super) credential: Option<Arc<ManagerLaneCredential>>,
    /// Held only while no action has read another port, or found none, since its exchange
    /// began: a move away clears it, so a listener the lane moves to, or back to, gets a
    /// fresh exchange, never this token.
    pub(super) token: Option<HeldToken>,
    /// The last port an action read (`Some(None)`: it found none); None before the first
    /// read.
    last_port: Option<Option<u16>>,
    /// Counts the changes of `last_port`. An action notes it when it reads the port, and
    /// stores a token, or clears or drops anything, only while it is unchanged.
    pub(super) port_epoch: u64,
}

impl LaneClientState {
    /// Note one port read and return the epoch the action works in. A read that differs
    /// from the last one (another port, or none) clears the token and starts a new epoch.
    pub(super) fn note_port(&mut self, read: Option<u16>) -> u64 {
        if self.last_port != Some(read) {
            self.last_port = Some(read);
            self.port_epoch += 1;
            self.token = None;
        }
        self.port_epoch
    }

    /// Whether `credential` is still the one held, compared by value as Swift's `==` does.
    pub(super) fn holds(&self, credential: &ManagerLaneCredential) -> bool {
        self.credential.as_deref() == Some(credential)
    }

    /// Clear the token only if it is still `used` and the epoch is still `epoch`. The epoch
    /// half guards against an equal token value from an earlier epoch; daemon tokens are
    /// 256-bit random, so only a test fixture produces one.
    pub(super) fn clear_token_if_still(&mut self, used: &HeldToken, epoch: u64) {
        if self.port_epoch == epoch && self.token.as_ref() == Some(used) {
            self.token = None;
        }
    }

    /// Drop the credential and the token.
    pub(super) fn drop_all(&mut self) {
        self.credential = None;
        self.token = None;
    }
}
