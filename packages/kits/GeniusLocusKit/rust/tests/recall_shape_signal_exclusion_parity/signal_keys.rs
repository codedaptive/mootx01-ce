// codechi:test zit
// (a)-(d): the `signal:*` keys against neutral and per-lane zeroing, the
// None-shape back-compat, and the ablation presets.

use std::collections::HashMap;
use std::sync::Arc;

use genius_locus_kit::recall::RecallShape;

use super::two_drawer_estate;
use super::support::{finals, matrix_req, shape, ConstantGraphCache, NOW};

const ALL_SIGNAL_KEYS: [&str; 8] = [
    RecallShape::SIGNAL_LOCUS,
    RecallShape::SIGNAL_BM25,
    RecallShape::SIGNAL_VECTOR,
    RecallShape::SIGNAL_FIELD_FIT,
    RecallShape::SIGNAL_MATRIX,
    RecallShape::SIGNAL_GRAPH,
    RecallShape::SIGNAL_PREFERENCE,
    RecallShape::SIGNAL_AGREEMENT,
];

#[test]
fn signal_graph_exclusion_redistributes_at_or_above_lane_zero() {
    let (mut coord, h) = two_drawer_estate();
    coord.register_graph_cache(&h, Arc::new(ConstantGraphCache { score: 0.8 }));

    let neutral = coord.recall_scored(&h, matrix_req(None), NOW + 10).expect("neutral");
    let lane_zero = coord
        .recall_scored(&h, matrix_req(Some(shape(&[("graph", 0.0)]))), NOW + 11)
        .expect("lane zero");
    let excluded = coord
        .recall_scored(&h, matrix_req(Some(shape(&[(RecallShape::SIGNAL_GRAPH, 0.0)]))), NOW + 12)
        .expect("excluded");

    let neutral_finals = finals(&neutral);
    let lane_zero_finals = finals(&lane_zero);
    assert!(!excluded.hits.is_empty());
    let mut changed = false;
    let mut strictly_above = false;
    for hit in &excluded.hits {
        if neutral_finals.get(&hit.id).is_some_and(|b| *b != hit.score.final_score) {
            changed = true;
        }
        if let Some(dropped) = lane_zero_finals.get(&hit.id) {
            assert!(
                hit.score.final_score >= *dropped,
                "redistributed exclusion must not read below per-lane zeroing for {}",
                hit.id
            );
            if hit.score.final_score > *dropped {
                strictly_above = true;
            }
        }
    }
    assert!(changed, "excluding the graph column must change a fused final");
    assert!(strictly_above, "redistribution must lift at least one included-column final");
}

#[test]
fn signal_agreement_exclusion_lowers_every_final() {
    let (coord, h) = two_drawer_estate();
    let neutral = coord.recall_scored(&h, matrix_req(None), NOW + 10).expect("neutral");
    let no_bonus = coord
        .recall_scored(&h, matrix_req(Some(shape(&[(RecallShape::SIGNAL_AGREEMENT, 0.0)]))), NOW + 11)
        .expect("no bonus");
    let neutral_finals = finals(&neutral);
    assert!(!no_bonus.hits.is_empty());
    for hit in &no_bonus.hits {
        let before = neutral_finals.get(&hit.id).expect("shared hit");
        assert!(hit.score.final_score < *before, "dropping the agreement bonus must lower {}", hit.id);
    }
}

/// The back-compat contract extends to the `signal:*` namespace through
/// `RecallShape::default_weight`: a None shape fuses byte-identically to a shape
/// that spells every key's default explicitly (1.0 everywhere, 0 for
/// `signal:vector`), and therefore to the `no_vector` preset. Mutation control:
/// spelling `signal:vector` at 1.0 instead changes the finals (the vector
/// budget re-enters the redistribution). Mirrors Swift test (c).
#[test]
fn none_shape_equals_default_signal_keys_and_no_vector() {
    let (mut coord, h) = two_drawer_estate();
    coord.register_graph_cache(&h, Arc::new(ConstantGraphCache { score: 0.8 }));
    let defaults: Vec<(&str, f32)> = ALL_SIGNAL_KEYS
        .iter()
        .map(|k| (*k, RecallShape::default_weight(k)))
        .collect();
    assert!(defaults.contains(&(RecallShape::SIGNAL_VECTOR, 0.0)));
    let neutral = coord.recall_scored(&h, matrix_req(None), NOW + 10).expect("neutral");
    let explicit = coord
        .recall_scored(&h, matrix_req(Some(shape(&defaults))), NOW + 11)
        .expect("explicit");
    let no_vector = coord
        .recall_scored(&h, matrix_req(RecallShape::preset("no_vector")), NOW + 12)
        .expect("no_vector");
    let ids_a: Vec<&str> = neutral.hits.iter().map(|x| x.id.as_str()).collect();
    let ids_b: Vec<&str> = explicit.hits.iter().map(|x| x.id.as_str()).collect();
    assert_eq!(ids_a, ids_b);
    let f_a: Vec<f32> = neutral.hits.iter().map(|x| x.score.final_score).collect();
    let f_b: Vec<f32> = explicit.hits.iter().map(|x| x.score.final_score).collect();
    let f_c: Vec<f32> = no_vector.hits.iter().map(|x| x.score.final_score).collect();
    assert_eq!(f_a, f_b);
    assert_eq!(f_a, f_c);

    let mut vector_on = defaults.clone();
    for pair in vector_on.iter_mut() {
        if pair.0 == RecallShape::SIGNAL_VECTOR { pair.1 = 1.0; }
    }
    let with_vector = coord
        .recall_scored(&h, matrix_req(Some(shape(&vector_on))), NOW + 13)
        .expect("with_vector");
    let f_d: Vec<f32> = with_vector.hits.iter().map(|x| x.score.final_score).collect();
    assert_ne!(f_a, f_d, "asking for the vector column must change the redistributed finals");
}

#[test]
fn ablation_presets_set_one_signal_key_each() {
    let expected = [
        ("no_locus", RecallShape::SIGNAL_LOCUS),
        ("no_field_fit", RecallShape::SIGNAL_FIELD_FIT),
        ("no_matrix", RecallShape::SIGNAL_MATRIX),
        ("no_graph", RecallShape::SIGNAL_GRAPH),
        ("no_preference", RecallShape::SIGNAL_PREFERENCE),
        ("no_agreement", RecallShape::SIGNAL_AGREEMENT),
        ("no_bm25", RecallShape::SIGNAL_BM25),
        ("no_vector", RecallShape::SIGNAL_VECTOR),
        ("no_encoder", RecallShape::SIGNAL_ENCODER),
    ];
    for (name, key) in expected {
        let s = RecallShape::preset(name).unwrap_or_else(|| panic!("preset {name} must resolve"));
        let mut want = HashMap::new();
        want.insert(key.to_string(), 0.0f32);
        assert_eq!(s.lane_weights, want, "preset {name} must exclude exactly {key}");
        assert!(RecallShape::PRESET_NAMES.contains(&name));
        assert!(!RecallShape::preset_description(name).is_empty());
    }
}
