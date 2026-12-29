//! `VaultResidentConfig`: the resident service's poll intervals.

/// The resident service's two poll intervals, in seconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VaultResidentConfig {
    /// The vault watcher's poll interval (default 10 s). At least 1 second:
    /// `VaultResidentService::start` refuses 0.
    pub poll_interval_seconds: u64,
    /// The estate-to-vault push interval (default 60 s). At least 1 second:
    /// `VaultResidentService::start` refuses 0.
    pub estate_poll_seconds: u64,
}

impl Default for VaultResidentConfig {
    fn default() -> Self {
        Self { poll_interval_seconds: 10, estate_poll_seconds: 60 }
    }
}
