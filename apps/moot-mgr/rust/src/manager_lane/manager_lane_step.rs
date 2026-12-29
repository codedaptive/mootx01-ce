//! The steps of one manager-lane check (S-572 item 1, S-573), as `status_reporting` reports
//! them before each request is sent.

/// A lane request a status sends: the exchange's start and finish, and the ping.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ManagerLaneStep {
    Start,
    Finish,
    /// Reported only with a token from a verified exchange in hand.
    Ping,
}
