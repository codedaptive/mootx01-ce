//! The token-counter type the transforms take.

pub(super) type Counter<'a> = dyn Fn(&str) -> u64 + 'a;
