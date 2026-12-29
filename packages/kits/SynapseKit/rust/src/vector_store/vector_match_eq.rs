//! `VectorMatch`: the `Eq` marker.

use super::VectorMatch;

// Manual Eq: `score: Option<f64>` is not Eq, so the marker is implemented by hand.
// Equality remains total here because `score` is always a
// finite ratio in [0,1] or None — never NaN — so the Eq marker's
// reflexivity contract holds. Ord (`vector_match_ord.rs`) reads only distance + item_id.
impl Eq for VectorMatch {}
