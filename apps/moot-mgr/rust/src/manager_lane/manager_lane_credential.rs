//! The in-memory manager-lane credential (S-527 item 1): the verifier's salt and count and
//! the derived keys, never the password. The verified session token the client holds beside
//! it is `HeldToken` (`manager_lane_client_token.rs`).

use std::fmt;

use super::manager_lane_keys::ManagerLaneKeys;

/// What moot-mgr holds for its run, in memory only. Debug prints
/// `ManagerLaneCredential(<redacted>)`; there is no Display and no Serialize. Compared by
/// value, as Swift's `Equatable` credential is.
#[derive(PartialEq, Eq)]
pub(crate) struct ManagerLaneCredential {
    pub(crate) salt: Vec<u8>,
    pub(crate) iterations: u32,
    pub(crate) keys: ManagerLaneKeys,
}

impl fmt::Debug for ManagerLaneCredential {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("ManagerLaneCredential(<redacted>)")
    }
}
