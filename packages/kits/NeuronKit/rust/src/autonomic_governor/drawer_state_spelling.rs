// autonomic_governor/drawer_state_spelling.rs
//
// The `drawer_state_spelling` function.

use locus_kit::adjectives::State;

/// The snapshot wire spelling of a drawer's belief state: the Swift case name.
pub(super) fn drawer_state_spelling(state: State) -> &'static str {
    match state {
        State::Active => "active",
        State::Pending => "pending",
        State::Contested => "contested",
        State::Accepted => "accepted",
        State::Superseded => "superseded",
        State::Decayed => "decayed",
        State::Withdrawn => "withdrawn",
        State::Expired => "expired",
        State::Rejected => "rejected",
        State::Tombstoned => "tombstoned",
    }
}
