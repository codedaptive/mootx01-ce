//! `build_views`: both passage views of one body, and the word list they share.

use std::collections::HashSet;
use super::passage_view_pair::PassageViewPair;
use super::char_classes::{fold, word};
use super::groups::groups;
use super::render::render;

fn words(s: &[char]) -> HashSet<String> {
    let folded: Vec<char> = s
        .iter()
        .flat_map(|c| fold(*c).chars().collect::<Vec<_>>())
        .collect();
    folded
        .split(|c| !word(*c))
        .filter(|s| !s.is_empty())
        .map(|s| s.iter().collect())
        .collect()
}

pub fn build_views(
    body: &str,
    query: &str,
    budget: usize,
) -> Result<PassageViewPair, &'static str> {
    if budget == 0 {
        return Err("budget must be a positive integer UTF-8 byte count");
    }
    let s: Vec<char> = body.chars().collect();
    let groups = groups(&s);
    let terms = words(&query.chars().collect::<Vec<_>>());
    let scores: Vec<usize> = groups
        .iter()
        .map(|[a, b]| terms.intersection(&words(&s[*a..*b])).count())
        .collect();
    let mut order: Vec<usize> = (0..groups.len()).collect();
    order.sort_by_key(|i| (std::cmp::Reverse(scores[*i]), *i));
    Ok(PassageViewPair {
        plain: render(&s, &groups, (0..groups.len()).collect(), budget),
        ordered: render(&s, &groups, order, budget),
    })
}
