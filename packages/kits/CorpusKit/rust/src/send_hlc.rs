//! The kit's one way to take a stamp from an HLC generator (R-295 item 5). The generator
//! refuses only at `(i64::MAX, i32::MAX)` and leaves its state unchanged; the refusal reaches
//! the caller as `CorpusKitError::CounterExhausted` rather than a trap or a made-up stamp.
use crate::error::{CorpusKitError, CorpusKitResult};
use substrate_types::hlc::{HLCError, HLCGenerator, HLC};

/// `generator.send(now)`, with its refusal as `CounterExhausted`. `send` never returns
/// `InvalidWireLength`; if it did, it surfaces as `InvalidConfiguration` with the HLC text.
pub(crate) fn send_hlc(generator: &mut HLCGenerator, now: i64) -> CorpusKitResult<HLC> {
    generator.send(now).map_err(|error| match error {
        HLCError::CounterExhausted => CorpusKitError::CounterExhausted,
        HLCError::InvalidWireLength(_) => CorpusKitError::InvalidConfiguration(error.to_string()),
    })
}

#[cfg(test)]
#[path = "send_hlc_tests.rs"]
mod tests;
