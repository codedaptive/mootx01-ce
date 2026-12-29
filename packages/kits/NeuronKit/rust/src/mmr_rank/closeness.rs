// mmr_rank/closeness.rs
//
// The `closeness` function, with its private helper `MAX_ENGRAM_DISTANCE`.

use engram_lib::{Engram, EngramLib};

/// Maximum Hamming distance between two 256-bit engrams. `distance`
/// returns 0..=256, so dividing by this maps any distance into [0, 1].
/// Named (not inlined) so the normalisation basis is stated in one place.
const MAX_ENGRAM_DISTANCE: f32 = 256.0;

/// Hamming distance normalised into a [0, 1] closeness score:
/// `1 − distance / MAX_ENGRAM_DISTANCE`. Identical engrams → 1.0, complete
/// bit-inverses → 0.0. Serves both the relevance term (candidate vs query)
/// and the similarity term (candidate vs selected).
pub(super) fn closeness(a: &Engram, b: &Engram) -> f32 {
    1.0 - (EngramLib::distance(a, b) as f32) / MAX_ENGRAM_DISTANCE
}
