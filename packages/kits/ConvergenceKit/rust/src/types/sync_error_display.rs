use super::sync_error::SyncError;

impl std::fmt::Display for SyncError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SyncError::NotEnabled => write!(f, "sync not enabled"),
            SyncError::AlreadyEnabled => write!(f, "sync already enabled"),
            SyncError::SchemaMismatch { expected, received } => {
                write!(f, "schema mismatch: expected v{}, received v{}", expected, received)
            }
            SyncError::KitMismatch { expected, received } => {
                write!(f, "kit id mismatch: expected {}, received {}", expected, received)
            }
            SyncError::TransportFailure { detail } => write!(f, "transport failure: {}", detail),
            SyncError::DecodingFailure { detail } => write!(f, "decoding failure: {}", detail),
            SyncError::EncodingFailure { detail } => write!(f, "encoding failure: {}", detail),
            SyncError::PeerUnreachable { identity } => write!(f, "peer unreachable: {}", identity),
            SyncError::AuthenticationFailed { detail } => {
                write!(f, "authentication failed: {}", detail)
            }
            SyncError::UnsupportedTable { name } => write!(f, "unsupported table: {}", name),
            SyncError::SchemaUpgradeRequired { detail } => write!(f, "schema upgrade required: {}", detail),
            SyncError::SchemaNewerThanBuild { detail } => write!(f, "schema newer than this build: {}", detail),
            SyncError::HlcCounterExhausted => write!(f, "hlc counter exhausted"),
            // Slot-registry errors
            SyncError::ReenrollRequired { slot, stale_epoch, current_epoch } => {
                write!(
                    f,
                    "reenroll required: slot {} stale epoch {} current epoch {}",
                    slot, stale_epoch, current_epoch
                )
            }
            SyncError::SlotExhausted { active_count } => {
                write!(f, "slot exhausted: {} active devices", active_count)
            }
        }
    }
}
