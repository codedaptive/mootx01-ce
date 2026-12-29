use super::*;

/// One entry as enumerated by `room_level_entries`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoomLevelEntry {
    pub wing: String,
    pub room: String,
    pub fingerprint: ContainerFingerprint,
}
