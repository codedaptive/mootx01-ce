use serde::Serialize;

/// Lower-engine lifecycle state.  The service transmits it unchanged, so an
/// observed active, already-running, or queued state is never manufactured as
/// a completion by the v2 projection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum V2DreamStatus {
    Completed,
    Active,
    AlreadyRunning,
    Queued,
}
