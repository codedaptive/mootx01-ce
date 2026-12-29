use substrate_kernel::float_vec_ops;

/// Remove the component of `unit` along the unit direction `mean_direction`:
/// `unit − (unit · m̂) m̂`. Returns `unit` unchanged when no mean direction is
/// fitted (empty) or its length does not match.
pub fn remove_mean_direction(unit: &[f32], mean_direction: &[f32]) -> Vec<f32> {
    if mean_direction.is_empty() || mean_direction.len() != unit.len() {
        return unit.to_vec();
    }
    let projection = float_vec_ops::dot(unit, mean_direction);
    let mut out = unit.to_vec();
    for d in 0..out.len() {
        out[d] -= projection * mean_direction[d];
    }
    out
}
