// topology_edge_cap.rs — topology_edge_cap: the bound on the edges the `/api/graph` room level
// serves among its drawers. Twin of Swift TopologyEdgeCap.

use std::collections::{HashMap, HashSet};

use crate::topology_wire_drawer::TopologyWireDrawer;
use crate::topology_wire_edge::TopologyWireEdge;

/// At most `limit` of `edges`, kept whole when they fit. Over the limit the edges are ranked
/// by type (tunnel, kgFact, association, then the rest), then touching a representative
/// drawer, then weight descending, then source, target and type; the structural spanning
/// forest over `drawers` (ranked edges that join two components, lattice and nmf_bond edges
/// left out) is kept first, then the other edges in rank order fill the rest.
pub fn topology_edge_cap(
    edges: Vec<TopologyWireEdge>,
    drawers: &[TopologyWireDrawer],
    limit: usize,
) -> Vec<TopologyWireEdge> {
    if edges.len() <= limit {
        return edges;
    }
    let representatives: HashSet<&str> = drawers
        .iter()
        .filter(|drawer| drawer.representative)
        .map(|drawer| drawer.id.as_str())
        .collect();
    let type_priority = |edge_type: &str| match edge_type {
        "tunnel" => 0,
        "kgFact" => 1,
        "association" => 2,
        _ => 3,
    };
    let touches_representative = |edge: &TopologyWireEdge| {
        representatives.contains(edge.source.as_str()) || representatives.contains(edge.target.as_str())
    };
    let mut ranked: Vec<usize> = (0..edges.len()).collect();
    ranked.sort_by(|lhs, rhs| {
        let left = &edges[*lhs];
        let right = &edges[*rhs];
        type_priority(&left.edge_type)
            .cmp(&type_priority(&right.edge_type))
            .then_with(|| touches_representative(right).cmp(&touches_representative(left)))
            .then_with(|| right.weight.total_cmp(&left.weight))
            .then_with(|| left.source.cmp(&right.source))
            .then_with(|| left.target.cmp(&right.target))
            .then_with(|| left.edge_type.cmp(&right.edge_type))
            .then_with(|| lhs.cmp(rhs))
    });
    let forest = spanning_forest(&edges, &ranked, drawers);
    let (first, rest): (Vec<usize>, Vec<usize>) = ranked.into_iter().partition(|index| forest.contains(index));
    first.into_iter().chain(rest).take(limit).map(|index| edges[index].clone()).collect()
}

/// The indexes of the ranked edges that join two components of `drawers`, union-find in
/// rank order, skipping lattice and nmf_bond edges and edges with an endpoint not in
/// `drawers`.
fn spanning_forest(edges: &[TopologyWireEdge], ranked: &[usize], drawers: &[TopologyWireDrawer]) -> HashSet<usize> {
    let node_index: HashMap<&str, usize> =
        drawers.iter().enumerate().map(|(index, drawer)| (drawer.id.as_str(), index)).collect();
    let mut parent: Vec<usize> = (0..drawers.len()).collect();
    fn root(parent: &mut [usize], index: usize) -> usize {
        let mut value = index;
        while parent[value] != value {
            value = parent[value];
        }
        let mut cursor = index;
        while parent[cursor] != cursor {
            let next = parent[cursor];
            parent[cursor] = value;
            cursor = next;
        }
        value
    }
    let mut forest = HashSet::new();
    for &index in ranked {
        let edge = &edges[index];
        if matches!(edge.edge_type.as_str(), "nmf_bond" | "lattice") {
            continue;
        }
        let (Some(&source), Some(&target)) =
            (node_index.get(edge.source.as_str()), node_index.get(edge.target.as_str()))
        else {
            continue;
        };
        let source_root = root(&mut parent, source);
        let target_root = root(&mut parent, target);
        if source_root != target_root {
            parent[target_root] = source_root;
            forest.insert(index);
        }
    }
    forest
}
