// stemmer/compute_r1.rs — compute_r1, the start of region R1.

use super::region_start;

/// R1 is the region after the first non-vowel following a vowel, or the end of
/// the word if no such position exists. Special-cases "gener", "commun", "arsen".
pub(super) fn compute_r1(chars: &[char]) -> usize {
    let s: String = chars.iter().collect();
    for prefix in &["gener", "commun", "arsen"] {
        if s.starts_with(prefix) {
            return prefix.len();
        }
    }
    region_start(chars, 0)
}
