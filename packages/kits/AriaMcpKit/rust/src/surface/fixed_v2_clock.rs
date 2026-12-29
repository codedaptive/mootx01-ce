//! `FixedV2Clock`: the core-memory clock, fixed at one call's `now`.

pub(crate) struct FixedV2Clock(pub(crate) i64);
