//! `MEMBER_PEAK_BYTES`: the charge `MEMBER_RECEIPT` states.

/// The measured peak `MEMBER_RECEIPT` states, which each test member is charged.
#[cfg(test)]
pub(in crate::process_model_runtime) const MEMBER_PEAK_BYTES: i64 = 300_000_000;
