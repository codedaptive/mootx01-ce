//! `SensitivityGrantLedger`: the daemon-RAM-only grant state of both tiers.

use std::sync::Mutex;

use super::grant::Grant;

/// Daemon-RAM-only grant ledger for out-of-band sensitivity grants. Thread-safe via `Mutex`.
#[derive(Debug, Default)]
pub struct SensitivityGrantLedger {
    pub(super) restricted: Mutex<Option<Grant>>,
    pub(super) secret: Mutex<Option<Grant>>,
}
