// complexity/normalise_joint.rs
//
// The `normalise_joint` function.

// Normalises a joint count matrix into a joint probability matrix.
pub(super) fn normalise_joint(joint: &[Vec<f32>]) -> Vec<Vec<f32>> {
    let total: f32 = joint.iter().flat_map(|r| r.iter()).sum();
    if total == 0.0 {
        return joint.to_vec();
    }
    joint.iter().map(|row| row.iter().map(|&c| c / total).collect()).collect()
}
