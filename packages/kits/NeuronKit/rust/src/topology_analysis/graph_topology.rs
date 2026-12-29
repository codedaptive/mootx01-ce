// topology_analysis/graph_topology.rs
//
// The `graph_topology` function.
// Over 150 lines: one function.

use std::collections::{BTreeMap, HashMap};
use substrate_ml::community_detection::CommunityDetection;
use substrate_ml::eigenvalue_centrality::EigenvalueCentrality;

use super::{
    TOPOLOGY_MAX_PASSES, TOPOLOGY_MAX_LEVELS, TOPOLOGY_RESOLUTION, KGFACT_CLIQUE_CAP,
    TopologyDrawerInput, TopologyTunnelInput, TopologyFactInput, GraphTopologyNode,
    GraphTopologyEdge, GraphTopologyCommunity, GraphTopology, epoch_to_iso8601,
};

// MARK: analysis

/// Compute the estate topology snapshot from plain descriptors.
///
/// Live/dead partition comes from the descriptors. All math — adjacency,
/// Louvain, centrality, community aggregation — runs over LIVE entities
/// only. Dead entities appear in the output (nodes with `community_id: -1`,
/// `centrality: 0.0`; edges with `tombstoned_ts` set) but never in the
/// adjacency, so they cannot shift community structure.
///
/// The graph is WEIGHTED: tunnel edges 1.0, kgFact shared-subject bonds 0.3,
/// lattice overlays 0.2. Lattice overlays group live drawers sharing a real,
/// non-"000" `udc_code` in a star topology.
///
/// ADJACENCY SPLIT: EigenvalueCentrality and Louvain run on the tunnel+kgFact
/// adjacency only. Lattice overlays remain visible but cannot mint
/// topology-artifact keystones or continents.
/// `estate` and `ts` thread into SubstrateML so VizGraph telemetry rows carry
/// the correct estate tag and timestamp. Callers must inject the timestamp —
/// never read a clock inside NeuronKit or SubstrateML.
pub fn graph_topology(
    drawers: &[TopologyDrawerInput],
    tunnels: &[TopologyTunnelInput],
    facts: &[TopologyFactInput],
    estate: &str,
    ts: f64,
) -> GraphTopology {
    let live: Vec<&TopologyDrawerInput> = drawers.iter().filter(|d| !d.tombstoned).collect();
    let dead: Vec<&TopologyDrawerInput> = drawers.iter().filter(|d| d.tombstoned).collect();
    let live_tunnels: Vec<&TopologyTunnelInput> = tunnels
        .iter()
        .filter(|t| t.tombstoned_at.is_none())
        .collect();
    let dead_tunnels: Vec<&TopologyTunnelInput> = tunnels
        .iter()
        .filter(|t| t.tombstoned_at.is_some())
        .collect();

    // The math universe is LIVE drawers only.
    let node_ids: Vec<&str> = live.iter().map(|d| d.id.as_str()).collect();
    let index_of: HashMap<&str, usize> =
        node_ids.iter().enumerate().map(|(i, s)| (*s, i)).collect();

    // Undirected WEIGHTED adjacency — SubstrateML's input shape.
    let mut adjacency: Vec<Vec<(usize, f64)>> = vec![Vec::new(); node_ids.len()];

    // Tunnel edges: explicit drawer-to-drawer structural links (weight 1.0).
    for t in &live_tunnels {
        let (Some(src), Some(tgt)) = (&t.source_drawer_id, &t.target_drawer_id) else {
            continue;
        };
        let (Some(&i), Some(&j)) = (index_of.get(src.as_str()), index_of.get(tgt.as_str())) else {
            continue;
        };
        if i == j {
            continue;
        }
        adjacency[i].push((j, 1.0));
        adjacency[j].push((i, 1.0));
    }

    // KGFact edges: group facts by subject; drawers sharing ≥1 identical
    // subject are weakly connected (weight 0.3). BTreeMap keeps subject
    // iteration deterministic.
    let mut subject_index: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for f in facts {
        subject_index
            .entry(f.subject.as_str())
            .or_default()
            .push(f.source_drawer_id.as_str());
    }
    let mut kg_edges: Vec<GraphTopologyEdge> = Vec::new();
    for (_, drawer_ids) in subject_index.iter().filter(|(_, v)| v.len() > 1) {
        // Dedup while preserving deterministic order.
        let mut unique: Vec<&str> = drawer_ids.clone();
        unique.sort_unstable();
        unique.dedup();
        // Cap group size to prevent O(n²) edge explosion on pathological
        // inputs (generic subject shared by many drawers).
        // Drawers beyond KGFACT_CLIQUE_CAP receive no bond for this subject.
        if unique.len() > KGFACT_CLIQUE_CAP {
            eprintln!(
                "NeuronKit.graph_topology: KGFact group has {} drawers; capping at {}",
                unique.len(), KGFACT_CLIQUE_CAP
            );
            unique.truncate(KGFACT_CLIQUE_CAP);
        }
        for i in 0..unique.len() {
            for j in (i + 1)..unique.len() {
                // created_ts is None: a shared-subject bond aggregates facts
                // filed at different instants — no single ingest instant.
                kg_edges.push(GraphTopologyEdge {
                    source: unique[i].to_string(),
                    target: unique[j].to_string(),
                    edge_type: "kgFact",
                    weight: 0.3,
                    created_ts: None,
                    tombstoned_ts: None,
                    kind: None,
                    lifecycle: None,
                    strength: None,
                    contested: false,
                    retired: false,
                    endorsed: false,
                    sensitivity: None,
                });
                if let (Some(&ni), Some(&nj)) = (index_of.get(unique[i]), index_of.get(unique[j])) {
                    if ni != nj {
                        adjacency[ni].push((nj, 0.3));
                        adjacency[nj].push((ni, 0.3));
                    }
                }
            }
        }
    }

    // Lattice edges: group live drawers by classified udc_code; for each group ≥2,
    // star-bond from the hub (earliest filed_at; id ascending on tie — deterministic
    // regardless of input permutation). Weight 0.2 — evidence hierarchy:
    // tunnel 1.0 (explicit) > kgFact 0.3 (derived semantic) > lattice 0.2
    // (derived classification). "000" is the unclassified sentinel, not a
    // classification, and never produces topology force.
    let mut lattice_edges: Vec<GraphTopologyEdge> = Vec::new();
    let mut code_groups: BTreeMap<&str, Vec<&TopologyDrawerInput>> = BTreeMap::new();
    for d in &live {
        if !d.udc_code.is_empty() && d.udc_code != "000" {
            code_groups.entry(d.udc_code.as_str()).or_default().push(d);
        }
    }
    for (_, group) in code_groups.iter().filter(|(_, v)| v.len() > 1) {
        // Hub = earliest filed_at; ties broken by id ascending (deterministic
        // across permuted input orders — same snapshot on every call).
        let hub = group
            .iter()
            .min_by(|a, b| a.filed_at.cmp(&b.filed_at).then(a.id.cmp(&b.id)))
            .unwrap();
        for member in group.iter().filter(|m| m.id != hub.id) {
            // created_ts: None — derived bond, no single ingest instant (mirrors kgFact).
            // tombstoned_ts: None — derived from live drawers only.
            lattice_edges.push(GraphTopologyEdge {
                source: hub.id.clone(),
                target: member.id.clone(),
                edge_type: "lattice",
                weight: 0.2,
                created_ts: None,
                tombstoned_ts: None,
                kind: None,
                lifecycle: None,
                strength: None,
                contested: false,
                retired: false,
                endorsed: false,
                sensitivity: None,
            });
        }
    }

    // ADJACENCY SPLIT — centrality and Louvain both run on tunnel+kgFact.
    // Lattice edges are visual overlays, not default clustering evidence. A
    // lattice star would otherwise create fake keystones and continents by
    // address alone.
    //
    // Thread estate and ts so VizGraph telemetry carries the correct estate
    // identifier and timestamp — not empty/0 defaults.
    let centralities = EigenvalueCentrality::compute(
        &adjacency,
        EigenvalueCentrality::DEFAULT_MAX_ITERATIONS,
        EigenvalueCentrality::DEFAULT_TOLERANCE,
        estate,
        ts,
    );

    // Full Louvain (phase 1 + aggregation) at the lens resolution over explicit
    // and semantic structure only. Lattice overlays remain visible edges but do
    // not decide community membership.
    let labels = CommunityDetection::detect_full(
        &adjacency,
        TOPOLOGY_MAX_LEVELS,
        TOPOLOGY_MAX_PASSES,
        TOPOLOGY_RESOLUTION,
        estate,
        ts,
    );

    // Normalize centrality to [0, 1] against the max value.
    let max_c = centralities.iter().cloned().fold(0.0_f64, f64::max);
    let norm = if max_c > 0.0 { max_c } else { 1.0 };

    let mut nodes: Vec<GraphTopologyNode> = live
        .iter()
        .enumerate()
        .map(|(i, d)| GraphTopologyNode {
            id: d.id.clone(),
            community_id: labels.get(i).map(|&l| l as i64).unwrap_or(0),
            centrality: centralities.get(i).map(|c| c / norm).unwrap_or(0.0),
            last_active_ts: Some(epoch_to_iso8601(d.event_time)),
            // Ingest clock, not event semantics: filed_at is when the drawer
            // entered the estate — the alive(t) playback boundary.
            created_ts: Some(epoch_to_iso8601(d.filed_at)),
            tombstoned_ts: None,
            // Empty-string udc_code ("" = unanchored sentinel) normalises to None
            // here so downstream consumers never receive an empty classification.
            udc_code: if d.udc_code.is_empty() { None } else { Some(d.udc_code.clone()) },
            sensitivity: d.sensitivity.clone(),
        })
        .collect();

    // Dead drawers APPENDED after the live nodes: community_id -1 is the
    // "no community" sentinel; centrality 0.0 — dead entities carry no
    // structural prominence.
    nodes.extend(dead.iter().map(|d| GraphTopologyNode {
        id: d.id.clone(),
        community_id: -1,
        centrality: 0.0,
        last_active_ts: Some(epoch_to_iso8601(d.event_time)),
        created_ts: Some(epoch_to_iso8601(d.filed_at)),
        tombstoned_ts: d.tombstoned_at.map(epoch_to_iso8601),
        // Dead nodes retain their code — informational and alive/dead-independent.
        udc_code: if d.udc_code.is_empty() { None } else { Some(d.udc_code.clone()) },
        sensitivity: d.sensitivity.clone(),
    }));

    let tunnel_edge = |t: &TopologyTunnelInput| -> Option<GraphTopologyEdge> {
        let src = t.source_drawer_id.as_ref()?;
        let tgt = t.target_drawer_id.as_ref()?;
        Some(GraphTopologyEdge {
            source: src.clone(),
            target: tgt.clone(),
            edge_type: "tunnel",
            weight: 1.0,
            created_ts: Some(epoch_to_iso8601(t.filed_at)),
            tombstoned_ts: t.tombstoned_at.map(epoch_to_iso8601),
            kind: t.kind.clone(),
            lifecycle: t.lifecycle.clone(),
            strength: t.strength.clone(),
            contested: t.contested,
            retired: t.retired,
            endorsed: t.endorsed,
            sensitivity: t.sensitivity.clone(),
        })
    };
    let mut edges: Vec<GraphTopologyEdge> =
        live_tunnels.iter().filter_map(|t| tunnel_edge(t)).collect();
    edges.extend(kg_edges);
    edges.extend(lattice_edges);
    // Dead tunnels appended last with the tombstone instant; they were
    // excluded from the adjacency above. Emitted order:
    // tunnels + kgFacts + lattice + dead tunnels.
    edges.extend(dead_tunnels.iter().filter_map(|t| tunnel_edge(t)));

    // Count distinct community labels to report the discovered partition.
    let mut distinct: Vec<usize> = labels.clone();
    distinct.sort_unstable();
    distinct.dedup();
    let community_count = distinct.len();

    // Per-community summaries: group live drawers by Louvain label, then
    // pick the dominant UDC code. BTreeMap keeps ids ordered so the final
    // sort's id-ascending tie-break is stable.
    let mut members_by_community: BTreeMap<i64, Vec<&TopologyDrawerInput>> = BTreeMap::new();
    for (i, d) in live.iter().enumerate() {
        let label = labels.get(i).map(|&l| l as i64).unwrap_or(0);
        members_by_community.entry(label).or_default().push(d);
    }
    let mut communities: Vec<GraphTopologyCommunity> = members_by_community
        .iter()
        .map(|(id, members)| {
            // Most frequent classified udc_code; frequency ties break
            // lexicographically ascending; "" when all codes are empty or "000".
            let mut counts: HashMap<&str, usize> = HashMap::new();
            for m in members {
                if !m.udc_code.is_empty() && m.udc_code != "000" {
                    *counts.entry(m.udc_code.as_str()).or_insert(0) += 1;
                }
            }
            let dominant = counts
                .iter()
                // On equal counts the lexicographically smaller code compares
                // greater here, so max_by selects it.
                .max_by(|a, b| a.1.cmp(b.1).then(b.0.cmp(a.0)))
                .map(|(code, _)| (*code).to_string())
                .unwrap_or_default();
            GraphTopologyCommunity {
                id: *id,
                size: members.len(),
                dominant_udc_code: dominant,
            }
        })
        .collect();
    communities.sort_by(|a, b| b.size.cmp(&a.size).then(a.id.cmp(&b.id)));

    GraphTopology {
        nodes,
        edges,
        community_count,
        communities,
    }
}
