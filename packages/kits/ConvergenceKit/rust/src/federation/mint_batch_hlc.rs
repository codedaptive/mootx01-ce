//! Mints the HLC that stamps one push envelope batch.

use super::*;
use substrate_types::hlc::HLCError;

/// Mint the push envelope's batch HLC from the engine's shared `generator`.
///
/// The generator is the same one that stamps observed changes arriving without
/// an HLC, so envelopes and records draw from one monotonic clock. When the
/// generator refuses (its clock cannot advance), the push is refused with
/// `SyncError::HlcCounterExhausted`, as Swift throws `hlcCounterExhausted`,
/// and the generator keeps its state: no stamp is made up (R-295). Any other
/// generator error (send has none today) is an `EncodingFailure` naming it, so
/// it is never reported as the counter refusal.
pub(super) fn mint_batch_hlc(generator: &Mutex<HLCGenerator>, now_ms: i64) -> SyncResult<PackedHLC> {
    match generator.lock().unwrap().send(now_ms) {
        Ok(h) => Ok(PackedHLC::from(h)),
        Err(HLCError::CounterExhausted) => Err(SyncError::HlcCounterExhausted),
        Err(e) => Err(SyncError::EncodingFailure { detail: format!("push: envelope HLC: {e}") }),
    }
}
