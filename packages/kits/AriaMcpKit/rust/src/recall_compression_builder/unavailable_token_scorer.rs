//! `UnavailableTokenScorer`: the scorer `unavailable` returns, holding the
//! reason every call refuses with.

pub(super) struct UnavailableTokenScorer { pub(super) reason: String }
