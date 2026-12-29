//! `GateState`: everything the gate changes, behind its one lock.
//!
//! No test file of its own: a plain record; the gate's tests drive it.

use super::live_token::LiveToken;
use super::manager_lane_throttle::ManagerLaneThrottle;
use super::open_exchange::OpenExchange;
use super::setup_window::SetupWindow;

/// One throttle covers setup codes and client proofs.
#[derive(Default)]
pub(super) struct GateState {
    pub(super) window: Option<SetupWindow>,
    pub(super) throttle: ManagerLaneThrottle,
    /// Oldest first.
    pub(super) exchanges: Vec<OpenExchange>,
    /// Oldest first.
    pub(super) tokens: Vec<LiveToken>,
    /// Counts successful sets, so a `start_exchange` whose store load spanned
    /// a set can tell that the verifier it loaded may be the replaced one.
    pub(super) generation: u64,
}
