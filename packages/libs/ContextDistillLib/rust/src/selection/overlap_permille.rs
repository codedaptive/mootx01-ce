//! `overlap_permille`: Jaccard overlap as a per-mille integer.

use std::collections::HashSet;

/// Compute Jaccard overlap as a per-mille integer.
///
/// Mirrors Python `_overlap_permille(left, right)`:
/// ```python
/// if not left or not right: return 0
/// return len(left & right) * 1000 // len(left | right)
/// ```
///
/// The union count is |left| + |right| - |intersection|, equal to Python's
/// `len(left | right)` without allocating a set. Integer division floors
/// (Python `//` and Rust `/` agree for non-negative values — no divergence).
pub fn overlap_permille(left: &HashSet<String>, right: &HashSet<String>) -> i64 {
    if left.is_empty() || right.is_empty() {
        return 0;
    }
    let intersection = left.iter().filter(|t| right.contains(*t)).count();
    let union = left.len() + right.len() - intersection;
    (intersection * 1000 / union) as i64
}
