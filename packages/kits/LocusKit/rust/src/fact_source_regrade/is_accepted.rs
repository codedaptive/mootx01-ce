use super::*;

/// Whether a fact holding `adjective` is accepted (raw 3): in scope only when
/// its source's write tightens.
pub fn is_accepted(adjective: i64) -> bool {
    adjective & STATE_FIELD == RowState::Accepted as i64
}
