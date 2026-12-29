use super::*;

/// Whether a fact holding `adjective` is in the re-grade's scope for every
/// source write: active, pending or contested.
pub fn covers(adjective: i64) -> bool {
    adjective & STATE_FIELD < RowState::Accepted as i64
}
