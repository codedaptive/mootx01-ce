// codechi:test zit
//! Cluster-A liveness over every six-bit state raw (LOCUSKIT_SPEC § 5).

use std::collections::BTreeSet;

use locus_kit::adjectives::State;
use locus_kit::drawer::Drawer;

const NOW: i64 = 1_790_000_000_000;

/// Only declared Cluster-A states decode as live across all six-bit raws.
#[test]
fn state_is_cluster_a_over_all_raws() {
    let expected = BTreeSet::from([0, 1, 2, 3]);
    let observed: BTreeSet<i64> = (0..64).filter(|&raw| State::from_raw(raw).is_cluster_a()).collect();
    assert_eq!(observed, expected, "observed-only: {:?}; missing: {:?}",
        observed.difference(&expected).collect::<Vec<_>>(),
        expected.difference(&observed).collect::<Vec<_>>());
}

/// A drawer is currently believed only for the declared Cluster-A state raws.
#[test]
fn drawer_is_currently_believed_over_all_raws() {
    let expected = BTreeSet::from([0, 1, 2, 3]);
    let observed: BTreeSet<i64> = (0..64).filter(|&raw| {
        let mut drawer = Drawer::new("sweep", "body", "node", "tester", NOW, "model");
        drawer.adjective_bitmap = raw;
        drawer.is_currently_believed()
    }).collect();
    assert_eq!(observed, expected, "observed-only: {:?}; missing: {:?}",
        observed.difference(&expected).collect::<Vec<_>>(),
        expected.difference(&observed).collect::<Vec<_>>());
}
