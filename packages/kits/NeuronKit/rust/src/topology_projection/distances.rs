// topology_projection/distances.rs
//
// The `distances` function.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};

pub(super) fn distances(
    seeds: &[String],
    members: &HashSet<&str>,
    adjacency: &BTreeMap<String, BTreeSet<String>>,
) -> HashMap<String, usize> {
    let mut result = HashMap::new();
    let mut queue = VecDeque::new();
    let mut sorted = seeds.to_vec();
    sorted.sort();
    for seed in sorted {
        result.insert(seed.clone(), 0);
        queue.push_back(seed);
    }
    while let Some(current) = queue.pop_front() {
        let next = result[&current] + 1;
        for neighbor in adjacency
            .get(&current)
            .into_iter()
            .flatten()
            .filter(|neighbor| members.contains(neighbor.as_str()))
        {
            if !result.contains_key(neighbor) {
                result.insert(neighbor.clone(), next);
                queue.push_back(neighbor.clone());
            }
        }
    }
    result
}
