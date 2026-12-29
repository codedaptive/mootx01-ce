// decay_share_provider.rs — DecayShareProvider, the source of share points for
// custody-mode-3 reconstruction.

use super::DecaySharePoint;

/// Supplies the sharing polynomial's points and how many of them remain valid at `now`.
pub trait DecayShareProvider {
    fn share_points(&self) -> &[DecaySharePoint];
    fn valid_share_count(&self, now: f64) -> usize;
}
