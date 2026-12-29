// topology_projection/partition_folds.rs
//
// The `partition_folds` function, with its private helpers `TARGET_FOLD_SIZE`, `MAX_FOLDS_PER_COMMUNITY`.

use crate::topology_analysis::GraphTopologyNode;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};

use super::distances::distances;
use super::fnv1a::fnv1a;

/// Target member count per fold. A community of at most this many members is
/// one fold. A larger community is split into
/// `min(MAX_FOLDS_PER_COMMUNITY, ceil(members / TARGET_FOLD_SIZE))` folds.
/// Seeds are picked farthest-first by graph distance, and each member joins its
/// nearest seed. That makes 192 a target and not a hard maximum: folds need not
/// be equal in size, and one can exceed it.
const TARGET_FOLD_SIZE: usize = 192;

/// Upper bound on folds per community. Above
/// `MAX_FOLDS_PER_COMMUNITY * TARGET_FOLD_SIZE` (12,288) members the average
/// fold exceeds `TARGET_FOLD_SIZE`.
const MAX_FOLDS_PER_COMMUNITY: usize = 64;

pub(super) fn partition_folds(
    members: &[&GraphTopologyNode],
    adjacency: &BTreeMap<String, BTreeSet<String>>,
) -> Vec<Vec<String>> {
    let mut ids: Vec<String> = members.iter().map(|node| node.id.clone()).collect();
    ids.sort();
    if ids.len() <= TARGET_FOLD_SIZE {
        return if ids.is_empty() { vec![] } else { vec![ids] };
    }
    let desired = ((ids.len() as f64 / TARGET_FOLD_SIZE as f64).ceil() as usize)
        .clamp(1, MAX_FOLDS_PER_COMMUNITY);
    let member_set: HashSet<&str> = ids.iter().map(String::as_str).collect();
    let score: HashMap<&str, f64> = members
        .iter()
        .map(|node| (node.id.as_str(), node.centrality))
        .collect();
    let first = ids
        .iter()
        .max_by(|a, b| {
            score[a.as_str()]
                .total_cmp(&score[b.as_str()])
                .then_with(|| b.cmp(a))
        })
        .unwrap()
        .clone();
    let mut seeds = vec![first];
    while seeds.len() < desired {
        let distance = distances(&seeds, &member_set, adjacency);
        let next = ids
            .iter()
            .filter(|id| !seeds.contains(id))
            .max_by(|a, b| {
                let ad = distance.get(a.as_str()).copied().unwrap_or(usize::MAX);
                let bd = distance.get(b.as_str()).copied().unwrap_or(usize::MAX);
                ad.cmp(&bd)
                    .then_with(|| score[a.as_str()].total_cmp(&score[b.as_str()]))
                    .then_with(|| b.cmp(a))
            })
            .cloned();
        match next {
            Some(id) => seeds.push(id),
            None => break,
        }
    }
    seeds.sort();
    let mut owner: HashMap<String, String> = HashMap::new();
    let mut distance: HashMap<String, usize> = HashMap::new();
    let mut queue = VecDeque::new();
    for seed in &seeds {
        owner.insert(seed.clone(), seed.clone());
        distance.insert(seed.clone(), 0);
        queue.push_back(seed.clone());
    }
    while let Some(current) = queue.pop_front() {
        let next_distance = distance[&current] + 1;
        for neighbor in adjacency
            .get(&current)
            .into_iter()
            .flatten()
            .filter(|neighbor| member_set.contains(neighbor.as_str()))
        {
            let current_owner = owner[&current].clone();
            let should_take = match distance.get(neighbor) {
                None => true,
                Some(old) if next_distance < *old => true,
                Some(old) if next_distance == *old => current_owner < owner[neighbor],
                _ => false,
            };
            if should_take {
                distance.insert(neighbor.clone(), next_distance);
                owner.insert(neighbor.clone(), current_owner);
                queue.push_back(neighbor.clone());
            }
        }
    }
    for id in &ids {
        if !owner.contains_key(id) {
            owner.insert(
                id.clone(),
                seeds[(fnv1a(id) % seeds.len() as u64) as usize].clone(),
            );
        }
    }
    let mut groups: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for id in ids {
        groups.entry(owner[&id].clone()).or_default().push(id);
    }
    groups.into_values().collect()
}
