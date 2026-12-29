// `pair_key`: the canonical unordered drawer-pair key (case-sensitive).

/// Canonical unordered pair key (smaller ID first).
pub fn pair_key(a: &str, b: &str) -> String {
    if a < b {
        format!("{a}||{b}")
    } else {
        format!("{b}||{a}")
    }
}
