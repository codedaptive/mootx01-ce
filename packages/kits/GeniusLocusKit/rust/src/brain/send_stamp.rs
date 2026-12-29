//! GeniusLocusKit's mapping of `HLCGenerator::send`. The generator refuses a
//! stamp only at the top of its range, (i64::MAX, i32::MAX), and leaves its
//! state unchanged when it does; GeniusLocusKit passes that refusal up as its
//! own `GeniusLocusKitError::CounterExhausted` rather than panicking or minting
//! a stamp (R-295). Twin of Swift `Brain/SendStamp.swift`.

use substrate_types::hlc::{HLCGenerator, HLC};

use crate::GeniusLocusKitError;

/// Sends on `hlc` at `now_millis`. Returns
/// `Err(GeniusLocusKitError::CounterExhausted)`, with the generator unchanged,
/// when it has no representable successor. `send`'s only refusal is
/// `HLCError::CounterExhausted`, so every error maps to it.
pub(crate) fn send_stamp(hlc: &mut HLCGenerator, now_millis: i64) -> Result<HLC, GeniusLocusKitError> {
    hlc.send(now_millis).map_err(|_| GeniusLocusKitError::CounterExhausted)
}
