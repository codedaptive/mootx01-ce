//! `OpenExchange`: an exchange `start_exchange` began and `finish_exchange`
//! has not taken.
//!
//! No test file of its own: a plain record; start_exchange_tests.rs and
//! finish_exchange_tests.rs drive it through the gate.

use super::manager_lane_verifier::ManagerLaneVerifier;
use std::time::SystemTime;

/// Holds a nonce and a verifier; the type has no Debug.
pub(super) struct OpenExchange {
    pub(super) id: String,
    /// `n=,r=<client nonce>`.
    pub(super) client_first_bare: String,
    pub(super) server_first: String,
    /// The client nonce followed by the server nonce.
    pub(super) nonce: String,
    pub(super) verifier: ManagerLaneVerifier,
    pub(super) expires_at: SystemTime,
}
