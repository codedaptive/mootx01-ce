// graph_centrality/build_centrality_graph.rs
//
// The `build_centrality_graph` function.

use std::collections::{BTreeMap, BTreeSet};
use locus_kit::drawer::Drawer;
use locus_kit::kg_fact::KGFact;
use locus_kit::tunnel::Tunnel;

use super::{KG_FACT_GROUP_CAP, CentralityGraph};

/// Build the canonical estate centrality graph. The shape and edge multiset are
/// fixed so every port feeds `keystones` the same graph and gets identical centralities.
///
/// Node set: all non-tombstoned drawers, sorted ascending by id.
///
/// Edges (unit weight, the keystones model — NOT the topology lens's weighted
/// 1.0/0.3/0.2 split):
///   1. Tunnel edges — each non-tombstoned tunnel with both endpoints present
///      and both in the live node set contributes one pair.
///   2. KGFact edges — drawers sharing a KGFact `subject` are bonded. Facts are
///      grouped by subject; within each subject group the distinct live
///      source-drawer IDs are sorted ascending, truncated to the first
///      `KG_FACT_GROUP_CAP` members, and all unordered pairs (i<j) of the
///      survivors are emitted.
///
/// Determinism: tunnels are iterated in input order (a stable `filed_at`-ordered
/// estate read), subject groups (BTreeMap) and their members (BTreeSet) are
/// sorted, so the same estate state always yields the same edge sequence.
pub fn build_centrality_graph(
    drawers: &[Drawer],
    tunnels: &[Tunnel],
    facts: &[KGFact],
) -> CentralityGraph {
    // Live node set + sorted node ids.
    let live: BTreeSet<&str> = drawers
        .iter()
        .filter(|d| d.tombstoned_at.is_none())
        .map(|d| d.id.as_str())
        .collect();
    let node_ids: Vec<String> = live.iter().map(|s| s.to_string()).collect();

    let mut edges: Vec<(String, String)> = Vec::new();

    // 1. Tunnel edges — explicit drawer-to-drawer structural links.
    for tunnel in tunnels {
        if tunnel.tombstoned_at.is_some() {
            continue;
        }
        let (Some(a), Some(b)) = (&tunnel.source_drawer_id, &tunnel.target_drawer_id) else {
            continue;
        };
        if a == b || !live.contains(a.as_str()) || !live.contains(b.as_str()) {
            continue;
        }
        edges.push((a.clone(), b.clone()));
    }

    // 2. KGFact edges — drawers sharing a subject. Group, sort, pair.
    let mut by_subject: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for fact in facts {
        if live.contains(fact.source_drawer_id.as_str()) {
            by_subject
                .entry(fact.subject.as_str())
                .or_default()
                .insert(fact.source_drawer_id.as_str());
        }
    }
    for members in by_subject.values() {
        if members.len() < 2 {
            continue;
        }
        // Cap the group: only the first KG_FACT_GROUP_CAP ids (ascending) are
        // bonded; the rest remain nodes without edges from this subject.
        let ordered: Vec<&str> = members.iter().copied().take(KG_FACT_GROUP_CAP).collect();
        for i in 0..ordered.len() {
            for j in (i + 1)..ordered.len() {
                edges.push((ordered[i].to_string(), ordered[j].to_string()));
            }
        }
    }

    CentralityGraph { node_ids, edges }
}
