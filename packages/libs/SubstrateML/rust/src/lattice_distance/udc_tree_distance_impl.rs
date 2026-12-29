// lattice_distance/udc_tree_distance_impl.rs
//
// Inherent impl of `UDCTreeDistance`.

use super::UDCTreeDistance;

impl UDCTreeDistance {
    /// Longest common prefix length, in characters.
    #[inline]
    pub fn longest_common_prefix_length(a: &str, b: &str) -> usize {
        let a_chars: Vec<char> = a.chars().collect();
        let b_chars: Vec<char> = b.chars().collect();
        let n = a_chars.len().min(b_chars.len());
        let mut i = 0;
        while i < n && a_chars[i] == b_chars[i] {
            i += 1;
        }
        i
    }

    /// UDC tree distance (cookbook § 8.3).
    ///
    /// Formula: raw = (len_a - lcp) + (len_b - lcp), divisor = max(len_a, len_b).
    /// Guard: both-empty strings are equal (caught by the identity check);
    /// when max_len = 0, return 0.0.
    ///
    /// The raw metric's codomain is [0, 2] (e.g. two non-empty strings with
    /// no common prefix and equal length yield raw = 2 * len / len = 2.0).
    /// CompositeDistance requires a normalized [0, 1] component and asserts
    /// this invariant. Clamp before returning to satisfy that invariant at
    /// the source.
    pub fn distance(a: &str, b: &str) -> f64 {
        if a == b {
            return 0.0;
        }
        let len_a = a.chars().count();
        let len_b = b.chars().count();
        let max_len = len_a.max(len_b);
        // Guard: both-empty are equal and caught above; a non-empty vs
        // empty pair yields max_len > 0. Explicit guard.
        if max_len == 0 {
            return 0.0;
        }
        let lcp = Self::longest_common_prefix_length(a, b);
        let raw = ((len_a - lcp) + (len_b - lcp)) as f64;
        // Clamp to [0, 1] — the raw metric's codomain is [0, 2] but
        // composite_distance requires a normalized [0, 1] component.
        (raw / max_len as f64).clamp(0.0, 1.0)
    }
}
