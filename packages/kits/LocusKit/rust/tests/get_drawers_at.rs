// codechi:test zit
//! `DrawerStore::get_drawers_at`: the batched by-id load at a chosen
//! hydration level, and the frame-aware reads that load through it
//! (`Estate::get_drawers_matching_frame`,
//! `Estate::hydrate_with_sensitivity_count`).
//!
//! `Structured` and `BitmapOnly` project every drawer column except `content`,
//! so a structured row equals the full row with an empty body; `Full` equals
//! `get_drawer`. The direct store cases run against the in-memory store, the
//! durable SQLite newtype (whose forward must not fall to the fail-loud trait
//! default; SQLite also pushes the projection into the engine) and an
//! `Arc<dyn DrawerStore>`.

use std::sync::Arc;

use locus_kit::drawer::Drawer;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::estate::Estate;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::filter::{Filter, HydrationLevel, RecallFrame};
use locus_kit::frames::CaptureFrame;

use crate::scratch::ScratchDir;

const NOW: i64 = 1_700_000_000_000;

/// The fixture's `i`th drawer id: a UUID (the store refuses any other id)
/// whose last group is `i`, so ids sort in index order.
fn id(i: usize) -> String {
    format!("00000000-0000-4000-8000-{i:012}")
}

/// A drawer with every structured column set away from its default, so a
/// column the projection dropped would read back different.
fn rich_drawer(i: usize) -> Drawer {
    let mut d = Drawer::new(
        id(i),
        format!("body of drawer {i}"),
        "room-node",
        "bilby",
        NOW + i as i64,
        "embed-v1",
    );
    d.source_file = Some(format!("source-{i}.md"));
    d.chunk_index = Some(i as i64);
    d.event_time = NOW - 1_000 + i as i64;
    d.removed_by_batch = Some("batch-1".to_string());
    d.provenance = 3;
    d.adjective_bitmap = 16 << 6; // sensitivity Elevated (bits 6-11)
    d.operational_bitmap = 1 << 2;
    d.udc_code = "004".to_string();
    d.udc_facets = Some("facet".to_string());
    d.wikidata_qid = Some("Q42".to_string());
    d.wikidata_qids_secondary = Some("Q1,Q2".to_string());
    d.ssc_facts = Some("fact one".to_string());
    d.subject = Some(format!("subject {i}"));
    d.subject_pipeline_version = Some("v1".to_string());
    d.subject_at = Some(NOW + 5);
    if i % 7 == 0 {
        // Tombstoned rows load unfiltered, as `get_drawer` returns them.
        d.tombstoned_at = Some(NOW + 9);
    }
    d
}

/// Run `check` against each backend, seeded with `count` rich drawers.
fn for_each_store(count: usize, check: impl Fn(&dyn DrawerStore)) {
    let seed = |store: &dyn DrawerStore| {
        // These are read fixtures: keep the capture path, but seed in one
        // transaction instead of paying for a source transaction per drawer.
        let drawers: Vec<Drawer> = (0..count).map(rich_drawer).collect();
        store.insert_capture_batch(&drawers, NOW).expect("seed drawers");
    };
    let memory = InMemoryDrawerStore::new(NOW, None).expect("in-memory store");
    seed(&memory);
    check(&memory);

    // `scratch` is declared before the store that opens inside it, so the store
    // closes before the directory is deleted.
    let scratch = ScratchDir::new("get-drawers-at");
    let path = scratch.file("get_drawers_at.db");
    let sqlite = SqliteDrawerStore::from_path(&path, NOW, None, 5.0).expect("sqlite store");
    seed(&sqlite);
    check(&sqlite);

    let shared: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).expect("in-memory store"));
    seed(shared.as_ref());
    check(&shared);
}

#[test]
fn structured_rows_carry_every_structured_column_and_no_content() {
    for_each_store(10, |store| {
        let ids: Vec<String> = (0..10).map(id).collect();
        for level in [HydrationLevel::Structured, HydrationLevel::BitmapOnly] {
            let rows = store.get_drawers_at(&ids, level).unwrap();
            assert_eq!(rows.len(), 10);
            for (row, id) in rows.iter().zip(&ids) {
                let mut expected = store.get_drawer(id).unwrap().expect("row exists");
                assert!(!expected.content.is_empty());
                expected.content = String::new();
                assert_eq!(row, &expected, "{level:?} row {id} is the full row minus its body");
            }
        }
    });
}

#[test]
fn full_rows_equal_get_drawer() {
    for_each_store(10, |store| {
        let ids: Vec<String> = (0..10).map(id).collect();
        let rows = store.get_drawers_at(&ids, HydrationLevel::Full).unwrap();
        assert_eq!(rows.len(), 10);
        for (row, id) in rows.iter().zip(&ids) {
            assert_eq!(Some(row.clone()), store.get_drawer(id).unwrap());
        }
    });
}

// slow: 901 present rows (one past CHUNK 900) seeded into each of three
// backends; the two in-memory backends' batch capture runs two coverage
// transactions per drawer, and each clones the whole in-memory state.
#[test]
fn ids_cross_a_chunk_in_first_occurrence_order_each_once() {
    // get_drawers_at's CHUNK is 900 (drawer_store_inmemory.rs); 901
    // present ids cross it, matching the Swift getDrawers chunk fixture.
    const COUNT: usize = 901;
    for_each_store(COUNT, |store| {
        // Newest first, an id repeated, and an absent id: the result keeps
        // the first occurrence of each present id, in the caller's order.
        let mut ids: Vec<String> = (0..COUNT).rev().map(id).collect();
        ids.insert(5, "absent".to_string());
        ids.push(id(COUNT - 1));
        let rows = store.get_drawers_at(&ids, HydrationLevel::Structured).unwrap();
        let got: Vec<String> = rows.iter().map(|d| d.id.clone()).collect();
        let want: Vec<String> = (0..COUNT).rev().map(id).collect();
        assert_eq!(got, want);
        assert!(rows.iter().all(|d| d.content.is_empty()));
        let full = store.get_drawers_at(&ids, HydrationLevel::Full).unwrap();
        assert_eq!(full.len(), COUNT);
        assert!(full.iter().all(|d| d.content == format!("body of drawer {}", d.id[24..].parse::<usize>().unwrap())));
    });
}

#[test]
fn an_empty_id_list_reads_nothing() {
    for_each_store(1, |store| {
        assert!(store.get_drawers_at(&[], HydrationLevel::Full).unwrap().is_empty());
    });
}

fn capture(estate: &Estate, content: &str, offset: i64) -> Drawer {
    let frame = CaptureFrame::new(content, CaptureChannel::Typed, "notes", LatticeAnchor::udc("0"), "bilby", "embed-v1");
    estate.capture(frame, NOW + offset).expect("capture")
}

fn estate_of_two() -> (Estate, Drawer, Drawer) {
    let store: Arc<InMemoryDrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).expect("store"));
    let estate = Estate::create(store as Arc<dyn DrawerStore>, OwnerCredentials::new("owner"), None).expect("estate");
    let needle = capture(&estate, "needle text", 1);
    let other = capture(&estate, "haystack", 2);
    (estate, needle, other)
}

fn frame(chain: Vec<Filter>, level: HydrationLevel) -> RecallFrame {
    let mut frame = RecallFrame::new(chain);
    frame.hydration_level = level;
    frame
}

#[test]
fn a_frame_read_returns_bodies_only_at_full() {
    let (estate, needle, other) = estate_of_two();
    let ids = vec![needle.id.clone(), other.id.clone()];
    let chain = vec![Filter::CurrentlyBelieve, Filter::Unconfirmed];
    for (level, has_body) in
        [(HydrationLevel::Structured, false), (HydrationLevel::BitmapOnly, false), (HydrationLevel::Full, true)]
    {
        let read = estate.get_drawers_matching_frame(&ids, &frame(chain.clone(), level)).unwrap();
        assert_eq!(read.admissible.len(), 2, "{level:?}");
        assert_eq!(read.loaded_ids.len(), 2, "{level:?}");
        assert!(read.admissible.iter().all(|d| d.content.is_empty() != has_body), "{level:?}");
        let counted = estate.hydrate_with_sensitivity_count(&ids, &frame(chain.clone(), level)).unwrap();
        assert_eq!(counted.rows.len(), 2, "{level:?}");
        assert!(counted.rows.iter().all(|d| d.content.is_empty() != has_body), "{level:?}");
    }
}

#[test]
fn a_content_predicate_frame_still_filters_on_content_at_every_level() {
    let (estate, needle, other) = estate_of_two();
    let ids = vec![needle.id.clone(), other.id.clone()];
    let chain = vec![Filter::CurrentlyBelieve, Filter::Unconfirmed, Filter::ContentMatches("needle".to_string())];
    // The predicate forces a `Full` load before evaluation, so it sees the
    // body; a `Structured` frame then returns the body it loaded, and a
    // `BitmapOnly` frame's rows are cleared after evaluation.
    for (level, body) in [
        (HydrationLevel::Structured, "needle text"),
        (HydrationLevel::BitmapOnly, ""),
        (HydrationLevel::Full, "needle text"),
    ] {
        let read = estate.get_drawers_matching_frame(&ids, &frame(chain.clone(), level)).unwrap();
        assert_eq!(read.admissible.iter().map(|d| d.id.clone()).collect::<Vec<_>>(), vec![needle.id.clone()], "{level:?}");
        assert_eq!(read.admissible[0].content, body, "{level:?}");
        let counted = estate.hydrate_with_sensitivity_count(&ids, &frame(chain.clone(), level)).unwrap();
        assert_eq!(counted.rows.iter().map(|d| d.id.clone()).collect::<Vec<_>>(), vec![needle.id.clone()], "{level:?}");
        assert_eq!(counted.rows[0].content, body, "{level:?}");
    }
}

#[test]
fn the_estate_by_id_load_forwards_the_level() {
    let (estate, needle, other) = estate_of_two();
    let ids = vec![other.id.clone(), needle.id.clone()];
    let structured = estate.get_drawers_at(&ids, HydrationLevel::Structured).unwrap();
    assert_eq!(structured.iter().map(|d| d.id.clone()).collect::<Vec<_>>(), ids);
    assert!(structured.iter().all(|d| d.content.is_empty()));
    let full = estate.get_drawers_at(&ids, HydrationLevel::Full).unwrap();
    assert_eq!(full.iter().map(|d| d.content.clone()).collect::<Vec<_>>(), ["haystack", "needle text"]);
}
