//! `next_combination`: the next index combination in lexicographic order.

/// Advances `indices` to the next combination of `size` values from [0, n)
/// in lexicographic order. Returns `true` on success, `false` when `indices`
/// is the last combination.
pub(super) fn next_combination(indices: &mut [usize], n: usize) -> bool {
    let k = indices.len();
    let mut i = k;
    loop {
        if i == 0 {
            return false;
        }
        i -= 1;
        if indices[i] < n - (k - i) {
            indices[i] += 1;
            for j in (i + 1)..k {
                indices[j] = indices[j - 1] + 1;
            }
            return true;
        }
    }
}
