// complexity/normalise.rs
//
// The `normalise` function.

// Normalises a raw count slice to a probability distribution.
// Returns all-zeros when sum is zero: InformationTheory treats a
// zero distribution as zero bits, which is correct.
pub(super) fn normalise(counts: &[f32]) -> Vec<f32> {
    let total: f32 = counts.iter().sum();
    if total == 0.0 || counts.is_empty() {
        return counts.to_vec();
    }
    counts.iter().map(|&c| c / total).collect()
}
