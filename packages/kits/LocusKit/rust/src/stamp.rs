//! The draw for a write stamp from the store's generator. The seam and upgrade
//! backfills' `estate_stamp::estate_stamp`, and the two in-transaction draws
//! that need the `HLCError` itself, call `send` and map its refusal through
//! `clock_refusal`.

use substrate_types::hlc::HLCGenerator;
use substrate_types::HLC;

use crate::error::LocusKitError;

/// Draws the next send stamp from `gen` at wall time `now` (ms).
///
/// `send` refuses only with `HLCError::CounterExhausted` (the wire-length
/// case belongs to decoding), which becomes `LocusKitError::HlcCounterExhausted`.
/// Callers draw before they write, so `?` on this refuses the write with
/// nothing written.
pub(crate) fn stamp(gen: &mut HLCGenerator, now: i64) -> Result<HLC, LocusKitError> {
    gen.send(now).map_err(|_| LocusKitError::HlcCounterExhausted)
}

#[cfg(test)]
#[path = "stamp_tests.rs"]
mod tests;
