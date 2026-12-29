// codechi:test zit
// --- Float-lane metric presets ---

use genius_locus_kit::recall::RecallShape;

#[test]
fn float_l2_sets_float_metric_and_leaves_defaults() {
    let s = RecallShape::preset("float-l2").unwrap();
    // The ONLY change from balanced is the float-lane metric.
    assert_eq!(s.float_metric, "l2");
    // All lane weights stay neutral — no fusion steering.
    assert!(s.lane_weights.is_empty());
    // Anti-similar set stays empty — no direction inversion.
    assert!(s.anti_similar_lanes.is_empty());
    // No frontier override — engine default applies.
    assert!(s.frontier_k.is_none());
    // Binary metric unchanged from the default.
    assert_eq!(s.binary_metric, "hamming");
    // Description is present in the catalog.
    assert!(!RecallShape::preset_description("float-l2").is_empty());
}

#[test]
fn float_dot_sets_float_metric_and_leaves_defaults() {
    let s = RecallShape::preset("float-dot").unwrap();
    // The ONLY change from balanced is the float-lane metric.
    assert_eq!(s.float_metric, "dot");
    // All lane weights stay neutral — no fusion steering.
    assert!(s.lane_weights.is_empty());
    // Anti-similar set stays empty — no direction inversion.
    assert!(s.anti_similar_lanes.is_empty());
    // No frontier override — engine default applies.
    assert!(s.frontier_k.is_none());
    // Binary metric unchanged from the default.
    assert_eq!(s.binary_metric, "hamming");
    // Description is present in the catalog.
    assert!(!RecallShape::preset_description("float-dot").is_empty());
}
