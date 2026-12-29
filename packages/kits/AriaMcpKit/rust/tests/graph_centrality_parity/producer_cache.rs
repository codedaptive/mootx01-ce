// codechi:test rit
//! The cache the producer registers: the faithful-wrapper proof, star structure,
//! KG-fact bonds, the empty estate and the edgeless estate.

use aria_mcp::estate_registry::EstateRegistry;
use genius_locus_kit::recall::GraphCache;
use neuron_kit::graph_centrality::build_centrality_graph;

use super::support::{build_star, capture, produced_cache, NOW};

// ── Faithful wrapper (the conformance proof) ────────────────────────────────────

/// The producer's cache MUST equal a direct neuron_kit::keystones call on the
/// producer's own (node_ids, edges) graph — bit-identical f32. Proves the
/// producer is a faithful cadence wrapper of the oracle and reinvents no math.
#[test]
fn producer_equals_direct_keystones() {
    let registry = EstateRegistry::new_inmemory();
    let (hub, _) = build_star(&registry, 4);

    let (cache, node_ids) = produced_cache(&registry);

    // Direct oracle call on the producer's graph — all drawers including hints.
    // No hint-drawer filter: hint drawers are normal graph nodes.
    let coord = registry.coord.lock().unwrap();
    let h = &registry.default.handle;
    let drawers: Vec<_> = coord
        .all_drawers(h)
        .unwrap()
        .into_iter()
        .collect();
    let tunnels = coord.all_tunnels(h).unwrap();
    let facts = coord.recall_kg_facts(h).unwrap();
    let graph = build_centrality_graph(&drawers, &tunnels, &facts);
    let ranked = neuron_kit::keystones(&graph.node_ids, &graph.edges, graph.node_ids.len(), "parity-test-estate", 0.0);
    let mut expected = std::collections::HashMap::new();
    for k in ranked {
        expected.insert(k.id, k.centrality as f32);
    }

    for id in &node_ids {
        let exp = expected.get(id).copied().unwrap_or(0.0);
        assert_eq!(
            cache.graph_score(id), exp,
            "cached score for {id} must equal the direct keystones score"
        );
    }
    assert!(cache.graph_score(&hub) > 0.0, "hub must carry positive centrality");
}

// ── Structure sanity ────────────────────────────────────────────────────────────

/// The hub of a star outranks every spoke — the eigenvalue-centrality behaviour
/// the keystones oracle guarantees, surfaced through the producer.
#[test]
fn hub_outscores_spokes() {
    let registry = EstateRegistry::new_inmemory();
    let (hub, spokes) = build_star(&registry, 4);
    let (cache, _) = produced_cache(&registry);
    let hub_score = cache.graph_score(&hub);
    for s in &spokes {
        assert!(
            hub_score > cache.graph_score(s),
            "hub centrality must exceed spoke {s}"
        );
    }
}

// ── KGFact edges contribute ─────────────────────────────────────────────────────

/// Two drawers sharing a KGFact subject are bonded by the producer even with no
/// tunnel between them — the kg_facts half of the adjacency is live. Eigenvalue
/// centrality normalizes the eigenvector, so the isolated node carries a tiny
/// residual rather than exact 0 — the meaningful claim is bonded > isolated.
#[test]
fn kg_fact_subject_bond_contributes() {
    let registry = EstateRegistry::new_inmemory();
    let a = capture(&registry, "fact source a");
    let b = capture(&registry, "fact source b");
    let c = capture(&registry, "fact source c");
    {
        let coord = registry.coord.lock().unwrap();
        let h = &registry.default.handle;
        coord.add_kg_fact(h, "S", "p", "o1", &a, NOW).expect("fact a");
        coord.add_kg_fact(h, "S", "p", "o2", &b, NOW + 1_000).expect("fact b");
    }
    let (cache, _) = produced_cache(&registry);
    assert!(
        cache.graph_score(&a) > cache.graph_score(&c),
        "subject-bonded drawer a must outrank the isolated drawer c"
    );
    assert!(
        cache.graph_score(&b) > cache.graph_score(&c),
        "subject-bonded drawer b must outrank the isolated drawer c"
    );
}

// ── Totality ───────────────────────────────────────────────────────────────

/// An estate with no drawers yields an empty cache; every score is 0.0.
#[test]
fn empty_estate_registers_zero_cache() {
    // _bare: a genuinely empty estate (no seeded AI_Charter_Hint wing drawers),
    // so the cache is empty and count() == 0.
    let registry = EstateRegistry::new_inmemory_bare();
    let (cache, _) = produced_cache(&registry);
    assert_eq!(cache.graph_score("nonexistent"), 0.0);
    assert_eq!(cache.count(), 0);
}

/// Captured drawers with NO edges score UNIFORMLY: eigenvalue centrality of an
/// edgeless graph gives every node the same normalized value.
#[test]
fn edgeless_estate_scores_uniformly() {
    let registry = EstateRegistry::new_inmemory();
    let d1 = capture(&registry, "lonely drawer one");
    let d2 = capture(&registry, "lonely drawer two");
    let (cache, _) = produced_cache(&registry);
    assert_eq!(
        cache.graph_score(&d1), cache.graph_score(&d2),
        "edgeless nodes must score uniformly (no structural prominence)"
    );
}
