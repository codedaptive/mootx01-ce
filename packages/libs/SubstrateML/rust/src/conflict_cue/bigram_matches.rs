//! `bigram_matches`: whether tokens `i` and `i + 1` form a listed bigram.

pub(super) fn bigram_matches(tokens: &[String], i: usize, set: &[&str]) -> bool {
    i + 1 < tokens.len() && set.contains(&format!("{} {}", tokens[i], tokens[i + 1]).as_str())
}
