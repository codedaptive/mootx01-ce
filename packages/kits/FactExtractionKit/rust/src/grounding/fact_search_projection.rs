use std::collections::HashSet;

use super::grounding_text::normalize;

pub struct FactSearchProjection;

impl FactSearchProjection {
    pub const VERSION: &'static str = "kgfact-search-v1";

    pub fn build(subject: &str, predicate: &str, object: &str, aliases: &[String]) -> String {
        let mut seen = HashSet::new();
        [subject, predicate, object]
            .into_iter()
            .map(str::to_string)
            .chain(aliases.iter().cloned())
            .filter_map(|part| {
                let value = normalize(&part);
                if value.is_empty() || !seen.insert(value.to_lowercase()) {
                    None
                } else {
                    Some(value)
                }
            })
            .collect::<Vec<_>>()
            .join(" ")
    }
}
