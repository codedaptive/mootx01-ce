// topology_projection/stable_keys.rs
//
// The `stable_keys` function.

use std::collections::{BTreeMap, HashMap, HashSet};

use super::raw_group::RawGroup;
use super::fnv1a::fnv1a;

pub(super) fn stable_keys(
    groups: &[RawGroup],
    previous: &HashMap<String, String>,
    prefix: &str,
) -> HashMap<String, String> {
    let mut candidates = Vec::new();
    let mut previous_sizes: HashMap<&str, usize> = HashMap::new();
    for key in previous.values() {
        *previous_sizes.entry(key.as_str()).or_default() += 1;
    }
    for group in groups {
        let mut counts: BTreeMap<String, usize> = BTreeMap::new();
        for member in &group.members {
            if let Some(key) = previous.get(member) {
                *counts.entry(key.clone()).or_default() += 1;
            }
        }
        for (key, overlap) in counts {
            let larger_membership = group
                .members
                .len()
                .max(previous_sizes.get(key.as_str()).copied().unwrap_or(0));
            if overlap * 2 <= larger_membership {
                continue;
            }
            candidates.push((group.raw_key.clone(), key, overlap, group.members.len()));
        }
    }
    candidates.sort_by(|a, b| {
        b.2.cmp(&a.2)
            .then_with(|| {
                (b.2 as f64 / b.3.max(1) as f64).total_cmp(&(a.2 as f64 / a.3.max(1) as f64))
            })
            .then_with(|| a.1.cmp(&b.1))
            .then_with(|| a.0.cmp(&b.0))
    });
    let mut result = HashMap::new();
    let mut used = HashSet::new();
    for (raw, old, _, _) in candidates {
        if !result.contains_key(&raw) && used.insert(old.clone()) {
            result.insert(raw, old);
        }
    }
    for group in groups {
        result
            .entry(group.raw_key.clone())
            .or_insert_with(|| format!("{prefix}-{:x}", fnv1a(&group.members.join("\u{1}"))));
    }
    result
}
