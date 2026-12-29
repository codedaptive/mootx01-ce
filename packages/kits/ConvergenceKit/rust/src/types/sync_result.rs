use super::sync_error::SyncError;

pub type SyncResult<T> = Result<T, SyncError>;
