// codechi:test zit
//! LOCUSKIT_SPEC § B-8c: recall's state-cluster filters admit only the declared raws of their cluster.

use std::collections::BTreeMap;
use locus_kit::filter::Filter;
use locus_kit::filter::StateCluster;

use super::support::*;

// --- Recall's state-cluster filters -----------------------------------------

/// One drawer per state raw 0..=63, sensitivity 0 and trust 0. The default
/// trust and sensitivity filters then admit every row, so the result of each
/// recall below is decided by the state filter alone.
fn seed_state_raws(f: &Fixture) -> BTreeMap<String, i64> {
    let mut seeded = BTreeMap::new();
    for raw in RAW_RANGE {
        let id = capture(f, &format!("r122 state raw {raw}"), NOW + raw);
        write_adjective_bitmap(f, &id, raw);
        assert_eq!(stored_adjective_bitmap(f, &id), raw, "fixture stores state raw {raw}");
        seeded.insert(id, raw);
    }
    seeded
}

/// Cluster A (know-now) is state raws 0-3. Raws 4-15 sit in cluster A by bit
/// position but are undeclared, so no positive cluster filter may admit them.
#[test]
fn v1_currently_believe_admits_only_declared_cluster_a_state_raws() {
    let f = fixture();
    let seeded = seed_state_raws(&f);
    let expected = [0, 1, 2, 3];
    let mismatches: Vec<String> = [
        admitted_mismatch("CurrentlyBelieve", &recalled_raws(&f, vec![Filter::CurrentlyBelieve], &seeded), &expected),
        admitted_mismatch(
            "StateInCluster(KnowNow)",
            &recalled_raws(&f, vec![Filter::StateInCluster(StateCluster::KnowNow)], &seeded),
            &expected,
        ),
    ]
    .into_iter()
    .flatten()
    .collect();
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}

/// Cluster B (knew-past) is state raws 16-19. Raws 20-31 sit in cluster B by bit
/// position but are undeclared.
#[test]
fn v1_used_to_believe_admits_only_declared_cluster_b_state_raws() {
    let f = fixture();
    let seeded = seed_state_raws(&f);
    let expected = [16, 17, 18, 19];
    let mismatches: Vec<String> = [
        admitted_mismatch("UsedToBelieve", &recalled_raws(&f, vec![Filter::UsedToBelieve], &seeded), &expected),
        admitted_mismatch(
            "StateInCluster(KnewPast)",
            &recalled_raws(&f, vec![Filter::StateInCluster(StateCluster::KnewPast)], &seeded),
            &expected,
        ),
    ]
    .into_iter()
    .flatten()
    .collect();
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}

/// Cluster C (terminal) is raw 32 only. Raw 33 (Tombstoned) is excluded by the
/// tombstone guard before any cluster filter runs. Raws 34-47 sit in cluster C
/// by bit position but are undeclared.
#[test]
fn v1_knew_once_and_erased_admits_only_the_declared_terminal_state_raw() {
    let f = fixture();
    let seeded = seed_state_raws(&f);
    let expected = [32];
    let mismatches: Vec<String> = [
        admitted_mismatch("KnewOnceAndErased", &recalled_raws(&f, vec![Filter::KnewOnceAndErased], &seeded), &expected),
        admitted_mismatch(
            "StateInCluster(Terminal)",
            &recalled_raws(&f, vec![Filter::StateInCluster(StateCluster::Terminal)], &seeded),
            &expected,
        ),
    ]
    .into_iter()
    .flatten()
    .collect();
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}
