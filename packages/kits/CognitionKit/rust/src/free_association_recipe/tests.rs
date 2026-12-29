// codechi:test rit
use super::*;
use std::collections::BTreeSet;

use super::support::{LEN, WING, add_edge, coord_with_parent};

// CK-FA-1: end to end. From a seed, the directly tunneled memory outranks the
// two-hop one, and a memory in a disconnected part of the graph never surfaces.
#[test]
fn ck_fa1_associates_reachable_excludes_unreachable() {
    let (coord, h) = coord_with_parent();
    // Seed component: S<->A, A<->C (C is two hops from S).
    add_edge(&coord, &h, "e1", "S", "A");
    add_edge(&coord, &h, "e2", "A", "S");
    add_edge(&coord, &h, "e3", "A", "C");
    add_edge(&coord, &h, "e4", "C", "A");
    // Disconnected component: D<->E.
    add_edge(&coord, &h, "e5", "D", "E");
    add_edge(&coord, &h, "e6", "E", "D");

    let assoc = run_free_association(&coord, &h, WING, "S", LEN, 10).expect("free association");
    let ids: Vec<&str> = assoc.iter().map(|a| a.drawer_id.as_str()).collect();

    assert!(ids.contains(&"A"), "the directly-tunneled memory surfaces");
    assert!(ids.contains(&"C"), "the two-hop memory surfaces, weaker");
    assert!(!ids.contains(&"S"), "the seed is not its own association");
    assert!(
        !ids.contains(&"D") && !ids.contains(&"E"),
        "the disconnected component never surfaces"
    );

    let a = assoc
        .iter()
        .find(|x| x.drawer_id == "A")
        .unwrap()
        .activation;
    let c = assoc
        .iter()
        .find(|x| x.drawer_id == "C")
        .unwrap()
        .activation;
    assert!(
        a > c,
        "direct neighbor outranks the two-hop memory: {a} vs {c}"
    );
}

// CK-FA-2: a seed that no tunnel touches has no associations.
#[test]
fn ck_fa2_seed_absent_from_graph_is_empty() {
    let (coord, h) = coord_with_parent();
    add_edge(&coord, &h, "e1", "A", "B");
    let assoc = run_free_association(&coord, &h, WING, "S", LEN, 10).expect("free association");
    assert!(assoc.is_empty());
}

// CK-FA-4 (ruling R-FP-SEED): one request walks identically in both ports.
// The tunnel ids are uppercase UUIDs; ARIA passes the seed lowercase. The
// recipe matches the seed and the endpoints up to letter case and seeds the
// walk with FNV-1a of the seed text as given. All six tunnels share one
// filing time, so the walk also depends on the id tie-break of the tunnel
// read. The expected values are conformance pins (see R-FP-SEED).
#[test]
fn ck_fa4_a_lowercase_seed_walks_the_pinned_path() {
    let s = "5EED0000-0000-4000-8000-00000000000A";
    let a = "A0000000-0000-4000-8000-00000000000A";
    let b = "B0000000-0000-4000-8000-00000000000B";
    let c = "C0000000-0000-4000-8000-00000000000C";
    let (coord, h) = coord_with_parent();
    for (i, (src, tgt)) in [(s, a), (a, s), (a, b), (b, c), (c, s), (s, c)].into_iter().enumerate() {
        add_edge(&coord, &h, &format!("e{i}"), src, tgt);
    }
    let seed = s.to_lowercase();
    assert_eq!(substrate_types::fnv::hash64(&seed), 3_891_872_656_029_073_409);
    let walked: Vec<String> = run_free_association(&coord, &h, WING, &seed, 2_000, 10)
        .expect("free association")
        .iter()
        .map(|x| format!("{}={}", x.drawer_id, x.activation))
        .collect();
    assert_eq!(
        walked,
        vec![
            "C0000000-0000-4000-8000-00000000000C=0.2555",
            "A0000000-0000-4000-8000-00000000000A=0.203",
            "B0000000-0000-4000-8000-00000000000B=0.085",
        ]
    );
    // Uppercase seed: matched up to case, but seeded with its own FNV hash.
    let upper: BTreeSet<String> = run_free_association(&coord, &h, WING, s, 2_000, 10)
        .unwrap()
        .into_iter()
        .map(|x| x.drawer_id)
        .collect();
    assert_eq!(upper, [a, b, c].into_iter().map(String::from).collect());
}
