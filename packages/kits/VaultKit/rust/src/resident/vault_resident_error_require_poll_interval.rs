//! `VaultResidentError::require_poll_interval`: the refusal of a zero poll
//! interval.

use super::vault_resident_error::VaultResidentError;

impl VaultResidentError {
    /// `InvalidPollInterval` naming `setting` when `seconds` is 0, else `Ok`.
    pub(crate) fn require_poll_interval(setting: &str, seconds: u64) -> Result<(), Self> {
        if seconds == 0 {
            return Err(Self::InvalidPollInterval { setting: setting.to_owned(), seconds: 0 });
        }
        Ok(())
    }
}
