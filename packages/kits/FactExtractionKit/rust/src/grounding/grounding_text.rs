use std::collections::HashSet;

use super::FactGroundingValidator;

pub(super) fn normalize(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub(super) fn normalized_aliases(aliases: &[String]) -> Vec<String> {
    let mut seen = HashSet::new();
    aliases
        .iter()
        .filter_map(|alias| {
            let value = normalize(alias);
            let key = value.to_lowercase();
            if value.is_empty()
                || value.chars().count() > FactGroundingValidator::MAXIMUM_FIELD_CHARACTERS
                || !seen.insert(key)
            {
                None
            } else {
                Some(value)
            }
        })
        .take(FactGroundingValidator::MAXIMUM_ALIAS_COUNT)
        .collect()
}

pub(super) fn occurrences(needle: &[char], haystack: &[char]) -> Vec<(usize, usize)> {
    if needle.is_empty() || needle.len() > haystack.len() {
        return vec![];
    }
    (0..=haystack.len() - needle.len())
        .filter_map(|start| {
            if haystack[start..start + needle.len()] == *needle {
                Some((start, start + needle.len()))
            } else {
                None
            }
        })
        .collect()
}

pub(super) fn grounding_tokens(value: &str) -> HashSet<String> {
    value
        .split(|character: char| !character.is_alphanumeric())
        .filter(|token| !token.is_empty())
        .map(str::to_lowercase)
        .collect()
}
