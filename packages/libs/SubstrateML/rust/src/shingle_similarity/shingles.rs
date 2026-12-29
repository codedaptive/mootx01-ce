//! `shingles`: The set of `WINDOW_SIZE`-Unicode-scalar lowercase shingles of `s`.

use std::collections::BTreeSet;

use super::WINDOW_SIZE;

/// The set of `WINDOW_SIZE`-Unicode-scalar lowercase shingles of `s`.
///
/// A string shorter than the window yields a single shingle (the whole
/// lowercased string) unless it is empty, in which case the set is empty.
/// `BTreeSet` keeps the set construction deterministic; only the
/// cardinalities feed the similarity, so the ordering is incidental.
pub fn shingles(s: &str) -> BTreeSet<String> {
    let lower = s.to_lowercase();
    let chars: Vec<char> = lower.chars().collect();
    let mut out = BTreeSet::new();
    if chars.len() < WINDOW_SIZE {
        // 1–2 Unicode scalars collapse to a single whole-string shingle; empty
        // input yields no shingle. Matches the canonical recall path.
        if !chars.is_empty() {
            out.insert(chars.iter().collect::<String>());
        }
        return out;
    }
    for i in 0..=(chars.len() - WINDOW_SIZE) {
        out.insert(chars[i..(i + WINDOW_SIZE)].iter().collect::<String>());
    }
    out
}
