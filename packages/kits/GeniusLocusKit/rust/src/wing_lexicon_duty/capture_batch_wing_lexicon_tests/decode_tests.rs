// codechi:test rit
// The batch path decodes each touched wing's counts row once, in memory and on SQLite.

use corpus_kit_providers::wing_lexicon_store::WingLexiconStore;
use locus_kit::adjectives::State;
use locus_kit::frames::CaptureFrame;

use super::test_support::{drawer_state, frame, open, open_sqlite, rows, text, NOW};

/// N fresh drawers into two wings: one counts-row decode per wing.
#[test]
// slow: coordinator captures write SSC facts through enrichment_stage::facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn fresh_batch_decodes_each_wing_counts_row_once() {
    let (mut coordinator, handle, backing) = open();
    // Seed both wings so each has a counts row to decode.
    for wing in ["First", "Second"] {
        coordinator.capture(&handle, frame(&format!("seed {wing} anchor"), wing, None), NOW).unwrap();
    }
    assert_eq!(rows(&backing, "corpus_provider_counts").len(), 2);
    let frames: Vec<CaptureFrame> = (0..24)
        .map(|i| frame(&format!("note {i} about anchor topic {}", i % 5), if i % 2 == 0 { "First" } else { "Second" }, None))
        .collect();
    let before = WingLexiconStore::counts_decodes_on_this_thread();
    coordinator.capture_batch(&handle, frames, NOW).unwrap();
    assert_eq!(WingLexiconStore::counts_decodes_on_this_thread() - before, 2, "one counts-row decode per wing, not one per row");
    assert_eq!(rows(&backing, "corpus_provider_count_references").len(), 26);
}

/// A re-import that supersedes N drawers of one wing: one counts-row
/// decode, every predecessor superseded, one supersedes tunnel each.
#[test]
// slow: coordinator captures write SSC facts through enrichment_stage::facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn superseding_batch_decodes_the_wing_counts_row_once() {
    let (mut coordinator, handle, backing) = open();
    let lineages: Vec<uuid::Uuid> = (0..12).map(|_| uuid::Uuid::new_v4()).collect();
    let seeds = coordinator.capture_batch(&handle,
        lineages.iter().enumerate().map(|(i, l)| frame(&format!("first draft {i} on topic {}", i % 3), "First", Some(*l))).collect(), NOW).unwrap();
    let before = WingLexiconStore::counts_decodes_on_this_thread();
    let successors = coordinator.capture_batch(&handle,
        lineages.iter().enumerate().map(|(i, l)| frame(&format!("second draft {i} about subject {}", i % 4), "First", Some(*l))).collect(), NOW + 1).unwrap();
    assert_eq!(WingLexiconStore::counts_decodes_on_this_thread() - before, 1, "one counts-row decode for the supersede batch");
    let superseded = State::Superseded.raw_value();
    for (seed, next) in seeds.iter().zip(&successors) {
        assert_eq!(drawer_state(&backing, &seed.id), superseded);
        assert_eq!(drawer_state(&backing, &next.id), State::Active.raw_value());
    }
    let tunnels = rows(&backing, "tunnels");
    for (seed, next) in seeds.iter().zip(&successors) {
        assert!(tunnels.iter().any(|t| text(t, "id") == format!("supersedes:{}:{}", next.id, seed.id)));
    }
    // References follow the successors only.
    let refs: Vec<String> = rows(&backing, "corpus_provider_count_references").iter().map(|r| text(r, "content_id")).collect();
    assert_eq!(refs.len(), 12);
    assert!(successors.iter().all(|d| refs.contains(&d.id)));
}

/// The batch path on a SQLite estate: a superseding re-import decodes
/// the wing's counts row once, every predecessor flips, and two frames of
/// a new lineage leave one head.
#[test]
// slow: coordinator captures write SSC facts through enrichment_stage::facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn sqlite_superseding_batch_through_the_coordinator_bracket() {
    let (mut coordinator, handle, backing, _dir) = open_sqlite();

    let lineages: Vec<uuid::Uuid> = (0..8).map(|_| uuid::Uuid::new_v4()).collect();
    let seeds = coordinator.capture_batch(&handle, lineages.iter().enumerate()
        .map(|(i, l)| frame(&format!("first draft {i} on topic {}", i % 3), "First", Some(*l))).collect(), NOW).unwrap();
    let before = WingLexiconStore::counts_decodes_on_this_thread();
    let successors = coordinator.capture_batch(&handle, lineages.iter().enumerate()
        .map(|(i, l)| frame(&format!("second draft {i} about subject {}", i % 4), "First", Some(*l))).collect(), NOW + 1).unwrap();
    assert_eq!(WingLexiconStore::counts_decodes_on_this_thread() - before, 1, "one counts-row decode for the supersede batch");
    let tunnels: Vec<String> = rows(&backing, "tunnels").iter().map(|t| text(t, "id")).collect();
    for (seed, next) in seeds.iter().zip(&successors) {
        assert_eq!(drawer_state(&backing, &seed.id), State::Superseded.raw_value());
        assert_eq!(drawer_state(&backing, &next.id), State::Active.raw_value());
        assert!(tunnels.contains(&format!("supersedes:{}:{}", next.id, seed.id)));
    }
    // Two frames of a new lineage in one batch: one head.
    let fresh_lineage = uuid::Uuid::new_v4();
    let pair = coordinator.capture_batch(&handle, vec![
        frame("brand new draft one", "First", Some(fresh_lineage)),
        frame("brand new draft two", "First", Some(fresh_lineage)),
    ], NOW + 2).unwrap();
    assert_eq!(drawer_state(&backing, &pair[0].id), State::Superseded.raw_value());
    assert_eq!(drawer_state(&backing, &pair[1].id), State::Active.raw_value());
}
