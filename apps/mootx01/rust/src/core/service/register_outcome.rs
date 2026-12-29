//! What registering a service did.

use std::path::PathBuf;

#[derive(Debug)]
pub enum RegisterOutcome {
    /// Unit written and started; carries the unit path.
    Registered(PathBuf),
    /// No systemd on this host: unit content returned for manual setup.
    ManualInstructions(String),
    /// The binary the unit points at is missing (e.g. moot-mgr not shipped).
    SkippedNoBinary(String),
    /// systemctl failed; carries the diagnostic.
    Failed(String),
}
