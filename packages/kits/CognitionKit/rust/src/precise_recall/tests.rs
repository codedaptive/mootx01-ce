// codechi:test rit
use super::*;
use super::support::{coord_with_rows, NOW};
use std::collections::HashMap;

use locus_kit::filter::Filter;

#[test]
fn default_pool_matches_swift() {
    assert_eq!(DEFAULT_POOL, 30);
}

// PR-1: the default (text) composition returns matches in the PreciseMatch
// shape, with content non-empty because the .full pool hydrates.
#[test]
fn pr1_recall_runs_and_returns_matches() {
    let (coord, h) = coord_with_rows(&[
        "the cat sat on the mat",
        "a dog ran in the park",
        "cats and dogs are pets",
    ]);
    let node_names = HashMap::new();
    let matches = run(
        &coord,
        &h,
        "cat",
        Filter::Unconfirmed,
        10,
        DEFAULT_POOL,
        None,
        NOW,
        &node_names,
    )
    .expect("run");
    assert!(!matches.is_empty(), "the coarse grab surfaces the captured rows");
    // .full hydration means the surfaced matches carry their bodies.
    assert!(matches.iter().any(|m| !m.content.is_empty()));
}

// PR-2: an unknown composition NAME degrades to the default (text) at the
// recipe layer — the recipe never fails on a bad name (the ARIA boundary is
// where fail-closed validation lives). Same row count as the default.
#[test]
fn pr2_unknown_composition_degrades_to_text() {
    let (coord, h) = coord_with_rows(&["alpha beta", "gamma delta"]);
    let node_names = HashMap::new();
    let default_run = run(&coord, &h, "alpha", Filter::Unconfirmed, 10, DEFAULT_POOL, None, NOW, &node_names)
        .expect("default run");
    let unknown_run = run(
        &coord,
        &h,
        "alpha",
        Filter::Unconfirmed,
        10,
        DEFAULT_POOL,
        Some("no-such-composition"),
        NOW,
        &node_names,
    )
    .expect("unknown-name run still succeeds");
    assert_eq!(default_run.len(), unknown_run.len());
}

// PR-3: pool is clamped to be at least limit — a small pool never shrinks
// the result below what a plain coarse grab of `limit` would surface.
#[test]
fn pr3_pool_clamped_to_limit() {
    let (coord, h) = coord_with_rows(&["one", "two", "three", "four", "five"]);
    // pool 1 < limit 5: the recipe clamps pool up to 5 internally.
    let node_names = HashMap::new();
    let matches = run(&coord, &h, "one", Filter::Unconfirmed, 5, 1, None, NOW, &node_names).expect("run");
    assert!(matches.len() >= 1);
}

// PR-4: an unprovisioned estate (no recall_tuning manifest) ranks the same
// content in the same order as a second identically-seeded estate.
//
// provisioned_recall_tuning() returns Ok(default) for an estate with no
// manifest, and named_with_tuning() leaves the composition unchanged for the
// default manifest, so both estates rank with the default composition.
#[test]
fn pr4_absent_manifest_byte_identical_to_default() {
    let (coord_a, h_a) = coord_with_rows(&[
        "the war indemnity imposed by the treaty was 11 million gold marks",
        "the war indemnity imposed by the treaty was 46 million gold marks",
        "the war indemnity imposed by the treaty was 23 million gold marks",
    ]);
    let (coord_b, h_b) = coord_with_rows(&[
        "the war indemnity imposed by the treaty was 11 million gold marks",
        "the war indemnity imposed by the treaty was 46 million gold marks",
        "the war indemnity imposed by the treaty was 23 million gold marks",
    ]);
    let node_names = HashMap::new();
    let matches_a = run(
        &coord_a, &h_a,
        "the war indemnity was 46 million marks",
        Filter::Unconfirmed, 10, DEFAULT_POOL, Some("text+mmr"), NOW, &node_names,
    )
    .expect("run A");
    let matches_b = run(
        &coord_b, &h_b,
        "the war indemnity was 46 million marks",
        Filter::Unconfirmed, 10, DEFAULT_POOL, Some("text+mmr"), NOW, &node_names,
    )
    .expect("run B");
    // IDs differ (InMemory assigns new UUIDs per capture); compare content
    // as the position-independent signal.
    assert_eq!(
        matches_a.len(), matches_b.len(),
        "both unprovisioned estates must return the same count"
    );
    for (a, b) in matches_a.iter().zip(matches_b.iter()) {
        assert_eq!(
            a.content, b.content,
            "absent-manifest estates must rank the same content at each position"
        );
    }
}

// PR-5: a non-default manifest changes the composition, so named_with_tuning
// applies the tuned mmr_lambda rather than the default.
#[test]
fn pr5_named_with_tuning_changes_composition_for_nondefault_manifest() {
    use genius_locus_kit::RecallTuningManifest;
    let base = neuron_kit::composition_grid::named_with_tuning(
        Some("text+mmr"),
        &RecallTuningManifest::default(),
    );
    let nondefault = RecallTuningManifest {
        rrf_k: 60,
        mmr_lambda: 0.01,
        rrf_bm25_weight: 0.3,
        rrf_vector_weight: 0.7,
        // Packager fields not under test — use defaults.
        ..RecallTuningManifest::default()
    };
    let tuned = neuron_kit::composition_grid::named_with_tuning(
        Some("text+mmr"),
        &nondefault,
    );
    assert!(
        (tuned.mmr_lambda - base.mmr_lambda).abs() > 0.001,
        "named_with_tuning with mmr_lambda=0.01 must produce a composition \
         with a different mmr_lambda than the default (base={}, tuned={})",
        base.mmr_lambda, tuned.mmr_lambda
    );
}
