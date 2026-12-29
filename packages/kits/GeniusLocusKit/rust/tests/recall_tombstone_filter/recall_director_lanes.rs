// codechi:test rit
use engram_lib::Engram;
use genius_locus_kit::recall::GLKRecallMode;
use genius_locus_kit::WriteMode;

use super::support::{NOW, provision_glk_estate, frame, tombstone, recalled};

// MARK: - RecallDirector lanes

/// The corpusOnly, hybrid, unionBest, locusOnly and nodeTreeNative lanes: the
/// drawer is recalled while live, and not once it is tombstoned, although its
/// LocusKit row and its vector rows are still there. Every mode runs before the
/// verdict, so a failure names each lane that let the drawer back.
#[test]
// slow: provision seeds hints through write_ssc_facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn recall_lanes_drop_tombstoned_drawer() {
    let modes = [
        GLKRecallMode::CorpusOnly,
        GLKRecallMode::Hybrid,
        GLKRecallMode::UnionBest,
        GLKRecallMode::LocusOnly,
        GLKRecallMode::NodeTreeNative,
    ];
    let (mut coord, handle, storage) = provision_glk_estate();
    let content = "xenon krypton argon noble gas periodic table element";
    let removed = coord
        .capture_with_mode(&handle, frame(content, "tombstone-filter"), NOW, WriteMode::Impatient)
        .expect("capture");
    let kept_content = "osmium iridium platinum dense transition metal";
    let kept = coord
        .capture_with_mode(&handle, frame(kept_content, "tombstone-filter"), NOW, WriteMode::Impatient)
        .expect("capture");

    // All modes read the same live estate before its one tombstone transition.
    for &mode in &modes {
        assert!(recalled(&coord, &handle, mode, content).contains(&removed.id),
            "{mode:?}: the live drawer is recalled");
    }
    tombstone(&removed.id, &storage);
    // The tombstone is written straight to CorpusKit's table, past GLK's
    // verbs, so nothing moved the recall generation; a verb's removal moves
    // it. A capture moves it here, so UnionBest reads afresh instead of
    // serving the fetch cached by the recall above.
    coord.capture(&handle, frame("unrelated filler row", "tombstone-filter"), NOW).expect("capture");
    let mut failures: Vec<String> = Vec::new();
    for mode in modes {
        if recalled(&coord, &handle, mode, content).contains(&removed.id) {
            failures.push(format!("{mode:?}: the tombstoned drawer came back"));
        }
        if !recalled(&coord, &handle, mode, kept_content).contains(&kept.id) {
            failures.push(format!("{mode:?}: live content was not recalled"));
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}

// MARK: - Distillation lane

/// `find_nearest_distilled` drops the tombstoned drawer and, at `limit 1`,
/// widens past it: the next live drawer fills the slot.
#[test]
fn find_nearest_distilled_drops_and_widens() {
    let (coord, handle, storage) = provision_glk_estate();
    let store = coord.vector_store_for(&handle).expect("vector store");
    let mut ids = Vec::new();
    for body in ["first planted row", "second planted row"] {
        let drawer = coord.capture(&handle, frame(body, "tombstone-filter"), NOW).expect("capture");
        store
            .add_vector(&drawer.id, &Engram::ZERO, "distillation-features-v1", "v1", NOW)
            .expect("add_vector");
        ids.push(drawer.id);
    }
    let nearest = coord.find_nearest_distilled(&handle, &Engram::ZERO, 1).expect("nearest");
    let first = nearest.first().expect("a match").item_id.clone();

    tombstone(&first, &storage);
    let after: Vec<String> = coord
        .find_nearest_distilled(&handle, &Engram::ZERO, 1)
        .expect("nearest")
        .into_iter()
        .map(|m| m.item_id)
        .collect();
    let live: Vec<String> = ids.into_iter().filter(|id| *id != first).collect();
    assert_eq!(after, live, "the tombstoned row leaves and the next live row takes its place");
}
