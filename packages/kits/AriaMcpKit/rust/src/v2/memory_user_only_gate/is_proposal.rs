//! Whether a drawer's state and trust make it a proposal.

use locus_kit::adjectives::{State, Trust};

/// Whether a drawer with this lifecycle state and trust tier is a proposal.
///
/// `propose` files a drawer with trust `Proposed` and state `Pending`
/// (GENIUSLOCUS_ARCHITECTURE_SPEC.md:162), so a pending row is a proposal
/// whatever its trust. Accepting keeps the trust bits, so a row with trust
/// `Proposed` stops being a proposal only once it is `Accepted`.
pub fn is_proposal(state: State, trust: Trust) -> bool {
    state == State::Pending || (trust == Trust::Proposed && state != State::Accepted)
}
