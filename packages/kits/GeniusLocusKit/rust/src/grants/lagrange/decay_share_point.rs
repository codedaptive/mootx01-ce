// decay_share_point.rs — DecaySharePoint, one point on the secret-sharing polynomial.

use super::DecayFieldElement;

/// One (xᵢ, yᵢ) share point on the secret-sharing polynomial.
#[derive(Clone, Copy)]
pub struct DecaySharePoint {
    pub x: DecayFieldElement,
    pub y: DecayFieldElement,
}
