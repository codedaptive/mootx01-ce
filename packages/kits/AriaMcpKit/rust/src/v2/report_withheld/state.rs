//! The withheld-count state of one call: whether it asked for the count, and
//! the count recorded so far.

#[derive(Default)]
pub(super) struct State { pub(super) enabled: bool, pub(super) count: Option<usize> }
