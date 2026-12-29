// codechi:test zit
//! `DrawerStore::active_tunnels_touching`: the batched active-tunnel read, by
//! kind subset and direction. Fixture: three kinds, edges in both directions,
//! tombstoned, retired and withdrawn tunnels, a room-level edge, and a
//! 300-id touching list. Its 128-id chunks cross two boundaries, and one
//! tunnel's ends fall in different chunks.
//!
//! Expectations are exact ordered id lists (`filed_at` ascending, then id).
//! Each case runs on the in-memory store, the SQLite store (which must forward
//! this method itself, not inherit the fail-loud trait default) and an
//! `Arc<dyn DrawerStore>`.

use std::sync::Arc;

use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::tunnel::{Tunnel, TunnelReadDirection};
use locus_kit::tunnel_operational::{TunnelKind, TunnelLifecycle};

use crate::scratch::ScratchDir;

/// Epoch seconds of the fixture's time origin; `filed_at` is in epoch milliseconds.
const BASE: i64 = 1_700_000_000;
const NOW: i64 = BASE;

const THREE_KINDS: [TunnelKind; 3] =
    [TunnelKind::References, TunnelKind::RespondsTo, TunnelKind::Supersedes];

/// `d-000` … `d-299`: chunks `d-000…d-127`, `d-128…d-255`, `d-256…d-299`.
fn touching() -> Vec<String> {
    (0..300).map(|i| format!("d-{i:03}")).collect()
}

fn tunnel(id: &str, kind: TunnelKind, source: Option<&str>, target: Option<&str>, offset: i64) -> Tunnel {
    let mut t = Tunnel::new(
        id.to_string(),
        "w".to_string(),
        "r1".to_string(),
        "w".to_string(),
        "r2".to_string(),
        format!("edge-{id}"),
        "bilby".to_string(),
        (BASE + offset) * 1000,
    );
    t.kind = kind;
    t.source_drawer_id = source.map(str::to_string);
    t.target_drawer_id = target.map(str::to_string);
    t
}

/// The shared fixture. Active, touching the list: t04 (10), t02 (50),
/// t06 (60), t05 (70), t11 (80), t01 (100), t03 (100, ties t01 → id).
fn seed(store: &dyn DrawerStore) {
    use TunnelKind::{References, RespondsTo, Supersedes};
    store.add_tunnel(&tunnel("t01", References, Some("d-005"), Some("d-200"), 100)).unwrap();
    store.add_tunnel(&tunnel("t02", RespondsTo, Some("d-150"), Some("d-010"), 50)).unwrap();
    store.add_tunnel(&tunnel("t03", Supersedes, Some("d-290"), Some("d-020"), 100)).unwrap();
    store.add_tunnel(&tunnel("t04", References, Some("d-260"), Some("d-261"), 10)).unwrap();
    store.add_tunnel(&tunnel("t05", RespondsTo, Some("d-130"), Some("x-outside"), 70)).unwrap();
    store.add_tunnel(&tunnel("t06", References, Some("x-outside"), Some("d-140"), 60)).unwrap();
    let mut tombstoned = tunnel("t07", References, Some("d-001"), Some("d-002"), 5);
    tombstoned.tombstoned_at = Some((BASE + 500) * 1000);
    store.add_tunnel(&tombstoned).unwrap();
    store.add_tunnel(&tunnel("t08", RespondsTo, Some("d-003"), Some("d-004"), 6)).unwrap();
    store.retire_tunnel("t08", "bilby", NOW).unwrap();
    store
        .add_tunnel(&tunnel("t09", Supersedes, Some("d-006"), Some("d-007"), 7).with_lifecycle(TunnelLifecycle::Withdrawn))
        .unwrap();
    store.add_tunnel(&tunnel("t10", References, Some("x-a"), Some("x-b"), 1)).unwrap();
    store.add_tunnel(&tunnel("t11", RespondsTo, Some("d-250"), None, 80)).unwrap();
}

/// Run `check` against each backend, freshly seeded.
fn for_each_store(check: impl Fn(&dyn DrawerStore)) {
    let memory = InMemoryDrawerStore::new(NOW, None).expect("in-memory store");
    seed(&memory);
    check(&memory);

    // The scratch guard is declared before the store, so the store closes
    // before the directory and its WAL/SHM siblings are removed.
    let scratch = ScratchDir::new("tunnels-by-kind");
    let path = scratch.file("tunnels_by_kind.db");
    let sqlite = SqliteDrawerStore::from_path(&path, NOW, None, 5.0).expect("sqlite store");
    seed(&sqlite);
    check(&sqlite);

    let shared: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).expect("in-memory store"));
    seed(shared.as_ref());
    check(&shared);
}

fn ids(read: Vec<Tunnel>) -> Vec<String> {
    read.into_iter().map(|t| t.id).collect()
}

#[test]
fn both_directions_across_chunks_reads_every_active_touching_tunnel_once_in_order() {
    for_each_store(|store| {
        let read = store.active_tunnels_touching(&THREE_KINDS, &touching(), TunnelReadDirection::Both).unwrap();
        assert_eq!(ids(read), ["t04", "t02", "t06", "t05", "t11", "t01", "t03"]);
    });
}

#[test]
fn outgoing_matches_the_source_end_only() {
    for_each_store(|store| {
        let read = store.active_tunnels_touching(&THREE_KINDS, &touching(), TunnelReadDirection::Outgoing).unwrap();
        assert_eq!(ids(read), ["t04", "t02", "t05", "t11", "t01", "t03"]);
    });
}

#[test]
fn incoming_matches_the_target_end_only() {
    for_each_store(|store| {
        let read = store.active_tunnels_touching(&THREE_KINDS, &touching(), TunnelReadDirection::Incoming).unwrap();
        assert_eq!(ids(read), ["t04", "t02", "t06", "t01", "t03"]);
    });
}

#[test]
fn a_kind_subset_excludes_other_kinds_and_never_the_withdrawn_edge() {
    for_each_store(|store| {
        let two = store
            .active_tunnels_touching(
                &[TunnelKind::References, TunnelKind::RespondsTo],
                &touching(),
                TunnelReadDirection::Both,
            )
            .unwrap();
        assert_eq!(ids(two), ["t04", "t02", "t06", "t05", "t11", "t01"]);
        let supersedes = store
            .active_tunnels_touching(&[TunnelKind::Supersedes], &touching(), TunnelReadDirection::Both)
            .unwrap();
        assert_eq!(ids(supersedes), ["t03"]);
    });
}

#[test]
fn a_short_list_reads_only_its_own_ends_and_empty_inputs_read_nothing() {
    for_each_store(|store| {
        let one = vec!["d-200".to_string()];
        assert_eq!(
            ids(store.active_tunnels_touching(&THREE_KINDS, &one, TunnelReadDirection::Both).unwrap()),
            ["t01"]
        );
        assert!(store.active_tunnels_touching(&THREE_KINDS, &one, TunnelReadDirection::Outgoing).unwrap().is_empty());
        assert!(store.active_tunnels_touching(&[], &touching(), TunnelReadDirection::Both).unwrap().is_empty());
        assert!(store.active_tunnels_touching(&THREE_KINDS, &[], TunnelReadDirection::Both).unwrap().is_empty());
    });
}

#[test]
fn tombstoned_retired_and_withdrawn_tunnels_are_excluded_although_their_ends_are_touched() {
    for_each_store(|store| {
        let ends: Vec<String> =
            ["d-001", "d-002", "d-003", "d-004", "d-006", "d-007"].iter().map(|s| s.to_string()).collect();
        assert!(store.active_tunnels_touching(&THREE_KINDS, &ends, TunnelReadDirection::Both).unwrap().is_empty());
        // Present in the full-history view, so the exclusion is the filter's.
        let all = ids(store.all_tunnels().unwrap());
        assert!(all.contains(&"t08".to_string()) && all.contains(&"t09".to_string()));
    });
}

/// Mixed id spellings, as both ports' writers produce them (spec B-11b):
/// `m1` stored with both endpoints uppercase, `m2` stored lowercase, `m3`
/// with a lowercase source and an uppercase target.
const MIXED_A: &str = "6f1c2a3b-4d5e-4f60-8a71-92b3c4d5e6f7";
const MIXED_B: &str = "0a1b2c3d-4e5f-4a6b-8c7d-8e9fa0b1c2d3";
const MIXED_C: &str = "deadbeef-0000-4000-8000-00000000c0de";

fn seed_mixed(store: &dyn DrawerStore) {
    use TunnelKind::{References, RespondsTo};
    let up = |s: &str| s.to_uppercase();
    store.add_tunnel(&tunnel("m1", References, Some(&up(MIXED_A)), Some(&up(MIXED_B)), 1)).unwrap();
    store.add_tunnel(&tunnel("m2", RespondsTo, Some(MIXED_B), Some(MIXED_C), 2)).unwrap();
    store.add_tunnel(&tunnel("m3", References, Some(MIXED_C), Some(&up(MIXED_A)), 3)).unwrap();
}

fn for_each_mixed_store(check: impl Fn(&dyn DrawerStore)) {
    let memory = InMemoryDrawerStore::new(NOW, None).expect("in-memory store");
    seed_mixed(&memory);
    check(&memory);
    let scratch = ScratchDir::new("tunnels-mixed");
    let path = scratch.file("tunnels_mixed.db");
    let sqlite = SqliteDrawerStore::from_path(&path, NOW, None, 5.0).expect("sqlite store");
    seed_mixed(&sqlite);
    check(&sqlite);
    let shared: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).expect("in-memory store"));
    seed_mixed(shared.as_ref());
    check(&shared);
}

#[test]
fn mixed_spellings_match_case_insensitively_and_keep_the_stored_spelling() {
    let kinds = [TunnelKind::References, TunnelKind::RespondsTo];
    for_each_mixed_store(|store| {
        // A lowercase request reaches the uppercase-stored ends, and an
        // uppercase request the lowercase-stored ones, in every direction.
        for a in [MIXED_A.to_string(), MIXED_A.to_uppercase()] {
            let both = store.active_tunnels_touching(&kinds, &[a.clone()], TunnelReadDirection::Both).unwrap();
            assert_eq!(ids(both), ["m1", "m3"], "both, requested as {a}");
            let out = store.active_tunnels_touching(&kinds, &[a.clone()], TunnelReadDirection::Outgoing).unwrap();
            assert_eq!(ids(out), ["m1"], "outgoing, requested as {a}");
            let inc = store.active_tunnels_touching(&kinds, &[a.clone()], TunnelReadDirection::Incoming).unwrap();
            assert_eq!(ids(inc), ["m3"], "incoming, requested as {a}");
        }
        for c in [MIXED_C.to_string(), MIXED_C.to_uppercase()] {
            let both = store.active_tunnels_touching(&kinds, &[c.clone()], TunnelReadDirection::Both).unwrap();
            assert_eq!(ids(both), ["m2", "m3"], "both, requested as {c}");
        }
        // The endpoints come back in the spelling the estate stored.
        let read = store.active_tunnels_touching(&kinds, &[MIXED_B.to_string()], TunnelReadDirection::Both).unwrap();
        let ends: Vec<(String, Option<String>, Option<String>)> =
            read.into_iter().map(|t| (t.id, t.source_drawer_id, t.target_drawer_id)).collect();
        assert_eq!(ends, [
            ("m1".to_string(), Some(MIXED_A.to_uppercase()), Some(MIXED_B.to_uppercase())),
            ("m2".to_string(), Some(MIXED_B.to_string()), Some(MIXED_C.to_string())),
        ]);
        // A requested id listed in both spellings reads each tunnel once.
        let twice = vec![MIXED_A.to_string(), MIXED_A.to_uppercase()];
        assert_eq!(ids(store.active_tunnels_touching(&kinds, &twice, TunnelReadDirection::Both).unwrap()), ["m1", "m3"]);
    });
}
