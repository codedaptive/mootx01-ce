//! The session token the manager-lane client holds (S-573): from the last exchange whose
//! server signature checked, bound to the port of that exchange.

use std::fmt;

/// A verified session token and the port it was verified on. Memory only; never in an
/// outcome, a log or a Debug form (Debug prints `HeldToken(<redacted>)`).
#[derive(Clone, PartialEq, Eq)]
pub(super) struct HeldToken {
    pub(super) value: String,
    pub(super) port: u16,
}

impl fmt::Debug for HeldToken {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("HeldToken(<redacted>)")
    }
}
