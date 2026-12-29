// codechi:test rit
use super::*;
use substrate_ml::random_walks::RandomWalks;

use super::support::{A_ID, B_ID, C_ID, LEN, SEED_ID, WING, add_directed_edge, coord_with_parent};

// CK-ER-1: the seed is excluded from results, A and B appear, and visited_count is at least 2.
#[test]
fn seed_visited_and_excluded_from_results() {
    let (coord, h) = coord_with_parent();
    // Seed → A; A → B; B → Seed (cycle).
    add_directed_edge(&coord, &h, "e1", SEED_ID, A_ID);
    add_directed_edge(&coord, &h, "e2", A_ID, B_ID);
    add_directed_edge(&coord, &h, "e3", B_ID, SEED_ID);

    let out = run_exploratory_recall(&coord, &h, WING, SEED_ID, LEN, RandomWalks::DEFAULT_RESTART_PROB as f32, 0)
        .unwrap();
    assert!(!out.results.iter().any(|r| r.drawer_id == SEED_ID));
    assert!(out.results.iter().any(|r| r.drawer_id == A_ID));
    assert!(out.results.iter().any(|r| r.drawer_id == B_ID));
    assert!(out.visited_count >= 2);
}

// CK-ER-2: seed absent from the graph → empty result.
#[test]
fn seed_absent_from_graph_yields_empty() {
    let (coord, h) = coord_with_parent();
    // Only A→B edge; SEED_ID has no edge.
    add_directed_edge(&coord, &h, "e1", A_ID, B_ID);

    let out = run_exploratory_recall(&coord, &h, WING, SEED_ID, LEN, RandomWalks::DEFAULT_RESTART_PROB as f32, 10)
        .unwrap();
    assert!(out.results.is_empty());
    assert_eq!(out.visited_count, 0);
}

// CK-ER-3: determinism — same inputs produce identical results.
#[test]
fn recipe_is_deterministic() {
    let (coord, h) = coord_with_parent();
    add_directed_edge(&coord, &h, "e1", SEED_ID, A_ID);
    add_directed_edge(&coord, &h, "e2", A_ID, B_ID);
    add_directed_edge(&coord, &h, "e3", B_ID, SEED_ID);

    let first =
        run_exploratory_recall(&coord, &h, WING, SEED_ID, LEN, RandomWalks::DEFAULT_RESTART_PROB as f32, 0)
            .unwrap();
    let second =
        run_exploratory_recall(&coord, &h, WING, SEED_ID, LEN, RandomWalks::DEFAULT_RESTART_PROB as f32, 0)
            .unwrap();
    assert_eq!(first, second);
}

// CK-ER-4: top-k truncation — k=1 returns only the most-visited drawer.
#[test]
fn top_k_truncates_results() {
    let (coord, h) = coord_with_parent();
    // Three-node cycle: seed → A → B → seed.
    add_directed_edge(&coord, &h, "e1", SEED_ID, A_ID);
    add_directed_edge(&coord, &h, "e2", A_ID, B_ID);
    add_directed_edge(&coord, &h, "e3", B_ID, SEED_ID);

    let out = run_exploratory_recall(&coord, &h, WING, SEED_ID, LEN, RandomWalks::DEFAULT_RESTART_PROB as f32, 1)
        .unwrap();
    assert_eq!(out.results.len(), 1);
}

// CK-ER-5: disconnected component is never visited from the seed.
#[test]
fn disconnected_component_not_visited() {
    let (coord, h) = coord_with_parent();
    // Seed ↔ A (connected).
    add_directed_edge(&coord, &h, "e1", SEED_ID, A_ID);
    add_directed_edge(&coord, &h, "e2", A_ID, SEED_ID);
    // B ↔ C (disconnected from seed).
    add_directed_edge(&coord, &h, "e3", B_ID, C_ID);
    add_directed_edge(&coord, &h, "e4", C_ID, B_ID);

    let out = run_exploratory_recall(&coord, &h, WING, SEED_ID, LEN, RandomWalks::DEFAULT_RESTART_PROB as f32, 0)
        .unwrap();
    assert!(!out.results.iter().any(|r| r.drawer_id == B_ID));
    assert!(!out.results.iter().any(|r| r.drawer_id == C_ID));
}

// CK-ER-6: capability gate — ExploratoryRecall is in the shipped set.
#[test]
fn capability_gate_is_exploratory_recall() {
    use crate::capability::{shipped_capabilities, NeuronKitCapability};
    let caps = shipped_capabilities();
    assert!(
        caps.contains(&NeuronKitCapability::ExploratoryRecall),
        "shipped capabilities must include ExploratoryRecall"
    );
}

// CK-ER-7: canonical conformance fixture, a three-node directed cycle.
// The recipe excludes the seed from results; A and B both appear.
// The RNG seed is derived inside run_exploratory_recall (fnv::hash64 of
// the seed id), so the test passes no seed.
//
// Graph: SEED_ID→A_ID, A_ID→B_ID, B_ID→SEED_ID.
// steps=1000, restart=0.15 (RandomWalks::DEFAULT_RESTART_PROB).
#[test]
fn canonical_conformance_fixture() {
    let (coord, h) = coord_with_parent();
    add_directed_edge(&coord, &h, "e1", SEED_ID, A_ID);
    add_directed_edge(&coord, &h, "e2", A_ID, B_ID);
    add_directed_edge(&coord, &h, "e3", B_ID, SEED_ID);

    let out =
        run_exploratory_recall(&coord, &h, WING, SEED_ID, 1000, RandomWalks::DEFAULT_RESTART_PROB as f32, 0)
            .unwrap();
    assert!(out.results.iter().any(|r| r.drawer_id == A_ID));
    assert!(out.results.iter().any(|r| r.drawer_id == B_ID));
    for w in out.results.windows(2) {
        assert!(w[0].visit_count >= w[1].visit_count);
    }
    assert!(!out.results.iter().any(|r| r.drawer_id == SEED_ID));
}
