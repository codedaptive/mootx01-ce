//! `state_name`: a fact or drawer state's wire spelling.

use locus_kit::adjectives::State;

/// The state's case name in lowercase. Both ports put this spelling on the
/// wire for a fact's `state` and `source_state`.
pub(super) fn state_name(state: State) -> &'static str {
    match state {
        State::Active => "active", State::Pending => "pending", State::Contested => "contested",
        State::Accepted => "accepted", State::Superseded => "superseded", State::Decayed => "decayed",
        State::Withdrawn => "withdrawn", State::Expired => "expired", State::Rejected => "rejected",
        State::Tombstoned => "tombstoned",
    }
}
