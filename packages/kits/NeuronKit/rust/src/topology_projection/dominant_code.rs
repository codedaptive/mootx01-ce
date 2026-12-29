// topology_projection/dominant_code.rs
//
// The `dominant_code` function.

use std::collections::BTreeMap;

pub(super) fn dominant_code(codes: &[String]) -> String {
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for code in codes
        .iter()
        .filter(|code| !code.is_empty() && code.as_str() != "000")
    {
        *counts.entry(code).or_default() += 1;
    }
    counts
        .into_iter()
        .max_by(|a, b| a.1.cmp(&b.1).then_with(|| b.0.cmp(a.0)))
        .map(|(code, _)| code.to_string())
        .unwrap_or_default()
}
