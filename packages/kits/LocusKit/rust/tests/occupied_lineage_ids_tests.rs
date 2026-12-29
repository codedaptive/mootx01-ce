// codechi:test rit
//! `DrawerStore::occupied_lineage_ids`: the indexed lookup of just the asked
//! lineages. Covers which rows count (every row: active at every trust and
//! sensitivity tier, withdrawn at every tier, erased, absorbed), the chunk
//! boundary of the bounded `IN` lists, and the rows-read seam that proves the
//! cost follows the asked lineages, not the estate.
//! Over 150 lines: the two lineage lookups' tests (`occupied_lineage_ids`, `drawers_carrying_lineages`) over one shared drawer and id fixture, kept whole under 300.

use locus_kit::adjectives::{AdjectiveSensitivity, State};
use locus_kit::drawer::Drawer;
use locus_kit::drawer_operational::DrawerFeatureFlags;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use std::collections::HashSet;
use substrate_lib::row_state::RowVerb;
use uuid::Uuid;

const NOW: i64 = 1_700_000_000;
const TEST_PARENT: &str = "00000000-0000-4000-8000-000000000001";

/// One drawer on its own lineage with the given bitmaps.
fn drawer(id: &str, lineage: Uuid, adjective: i64, operational: i64, tombstoned: bool) -> Drawer {
    let mut d = Drawer::new(id, format!("content {id}"), TEST_PARENT, "test", NOW, "test-v1");
    d.lineage_id = lineage;
    d.adjective_bitmap = adjective;
    d.operational_bitmap = operational;
    d.udc_code = "001".to_string();
    if tombstoned {
        d.tombstoned_at = Some(NOW + 100);
    }
    d
}

/// A fresh, valid drawer id for index `i`.
fn id(i: usize) -> String {
    format!("{i:08x}-0000-4000-8000-000000000000")
}

#[test]
fn every_row_kind_blocks() {
    let store = InMemoryDrawerStore::new(NOW, None).expect("store");
    let (active, confirm, secret) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    let (withdrawn, erased, absorbed, absent) =
        (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    let (w_restricted, w_secret, w_untrusted) = (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    store.add_drawer(&drawer(&id(1), active, 0, 0, false), NOW).unwrap();
    // trust field = bits 18-23; raw 4 is the requires-confirmation floor.
    store.add_drawer(&drawer(&id(2), confirm, 4 << 18, 0, false), NOW).unwrap();
    // sensitivity field = bits 6-11.
    store
        .add_drawer(&drawer(&id(3), secret, (AdjectiveSensitivity::Secret as i64) << 6, 0, false), NOW)
        .unwrap();
    // Withdrawn is reached through the verb, never at insert.
    store.add_drawer(&drawer(&id(4), withdrawn, 0, 0, false), NOW).unwrap();
    store
        .mutate_state(&id(4), State::Withdrawn, RowVerb::Retract, "test", None, NOW)
        .unwrap();
    // Withdrawn rows above the default sensitivity ceiling or below the
    // default trust floor block too: every row blocks.
    for (n, (lineage, adjective)) in [
        (w_restricted, (AdjectiveSensitivity::Restricted as i64) << 6),
        (w_secret, (AdjectiveSensitivity::Secret as i64) << 6),
        (w_untrusted, 4i64 << 18),
    ]
    .into_iter()
    .enumerate()
    {
        let row_id = id(10 + n);
        store.add_drawer(&drawer(&row_id, lineage, adjective, 0, false), NOW).unwrap();
        store
            .mutate_state(&row_id, State::Withdrawn, RowVerb::Retract, "test", None, NOW)
            .unwrap();
    }
    store.add_drawer(&drawer(&id(5), erased, 0, 0, true), NOW).unwrap();
    store
        .add_drawer(
            &drawer(&id(6), absorbed, 0, DrawerFeatureFlags::REPRESENTED_BY_VAGUE, false),
            NOW,
        )
        .unwrap();

    let result = store
        .occupied_lineage_ids(
            &[
                active, confirm, secret, withdrawn, w_restricted, w_secret, w_untrusted, erased,
                absorbed, absent,
            ],
        )
        .unwrap();
    let expected: HashSet<Uuid> = [
        active, confirm, secret, withdrawn, w_restricted, w_secret, w_untrusted, erased, absorbed,
    ]
    .into_iter()
    .collect();
    assert_eq!(result.lineage_ids, expected);
    assert_eq!(result.rows_read, 9, "one row per asked lineage that exists; none for the absent one");
}

#[test]
fn rows_read_follow_the_asked_lineages_not_the_estate_size() {
    let store = InMemoryDrawerStore::new(NOW, None).expect("store");
    let mut asked = Vec::new();
    for i in 0..60 {
        let lineage = Uuid::new_v4();
        if i < 3 {
            asked.push(lineage);
        }
        store.add_drawer(&drawer(&id(i), lineage, 0, 0, false), NOW).unwrap();
    }
    let result = store.occupied_lineage_ids(&asked).unwrap();
    assert_eq!(result.lineage_ids, asked.iter().copied().collect::<HashSet<_>>());
    assert_eq!(result.rows_read, 3, "3 asked lineages in a 60-drawer estate read 3 rows, not 60");
    let none = store.occupied_lineage_ids(&[Uuid::new_v4(), Uuid::new_v4()]).unwrap();
    assert!(none.lineage_ids.is_empty());
    assert_eq!(none.rows_read, 0);
}

#[test]
fn an_ask_larger_than_one_in_list_chunk_finds_a_lineage_in_every_chunk() {
    let store = InMemoryDrawerStore::new(NOW, None).expect("store");
    // 1,200 distinct lineages are 2,400 bound spellings: three statements.
    let asked: Vec<Uuid> = (0..1_200).map(|_| Uuid::new_v4()).collect();
    let (first, middle, last) = (asked[0], asked[600], asked[1_199]);
    store.add_drawer(&drawer(&id(1), first, 0, 0, false), NOW).unwrap();
    store.add_drawer(&drawer(&id(2), middle, 0, 0, false), NOW).unwrap();
    store.add_drawer(&drawer(&id(3), last, 0, 0, true), NOW).unwrap();
    let result = store.occupied_lineage_ids(&asked).unwrap();
    let expected: HashSet<Uuid> = [first, middle, last].into_iter().collect();
    assert_eq!(result.lineage_ids, expected);
    assert_eq!(result.rows_read, 3);
}

#[test]
fn drawers_carrying_lineages_returns_the_hydrated_rows_of_the_asked_lineages() {
    let store = InMemoryDrawerStore::new(NOW, None).expect("store");
    let (live, erased, other, absent) =
        (Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4());
    store.add_drawer(&drawer(&id(1), live, 0, 0, false), NOW).unwrap();
    store.add_drawer(&drawer(&id(2), erased, 0, 0, true), NOW).unwrap();
    store.add_drawer(&drawer(&id(3), other, 0, 0, false), NOW).unwrap();
    let rows = store.drawers_carrying_lineages(&[live, erased, absent]).unwrap();
    let ids: HashSet<String> = rows.iter().map(|d| d.id.clone()).collect();
    assert_eq!(ids, [id(1), id(2)].into_iter().collect::<HashSet<_>>());
    // Content rides along (full hydration): the resume check compares it.
    let live_row = rows.iter().find(|d| d.lineage_id == live).unwrap();
    assert_eq!(live_row.content, format!("content {}", id(1)));
    assert!(rows.iter().find(|d| d.lineage_id == erased).unwrap().tombstoned_at.is_some());
    assert!(store.drawers_carrying_lineages(&[]).unwrap().is_empty());
}

#[test]
fn drawers_carrying_lineages_finds_a_row_in_every_in_list_chunk() {
    let store = InMemoryDrawerStore::new(NOW, None).expect("store");
    let asked: Vec<Uuid> = (0..1_200).map(|_| Uuid::new_v4()).collect();
    store.add_drawer(&drawer(&id(1), asked[0], 0, 0, false), NOW).unwrap();
    store.add_drawer(&drawer(&id(2), asked[600], 0, 0, false), NOW).unwrap();
    store.add_drawer(&drawer(&id(3), asked[1_199], 0, 0, false), NOW).unwrap();
    let rows = store.drawers_carrying_lineages(&asked).unwrap();
    let got: HashSet<Uuid> = rows.iter().map(|d| d.lineage_id).collect();
    assert_eq!(got, [asked[0], asked[600], asked[1_199]].into_iter().collect::<HashSet<_>>());
}
