//! `SyncMode`: Sync mode recorded in the estate's manifest.

/// Sync mode recorded in the estate's manifest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncMode {
    None,
    CloudKit,
    Federation,
}

impl SyncMode {
    /// Encode to the `active_storage_mode` manifest integer.
    /// 0 = None, 1 = CloudKit, 2 = Federation.
    pub fn to_storage_mode(self) -> i64 {
        match self {
            SyncMode::None        => 0,
            SyncMode::CloudKit    => 1,
            SyncMode::Federation  => 2,
        }
    }
}
