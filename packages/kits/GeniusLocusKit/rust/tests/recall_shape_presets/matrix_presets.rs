// codechi:test zit
// The matrix-column presets: single-column and multi-column.

use genius_locus_kit::recall::RecallShape;

#[test]
fn matrix_column_presets_amplify_their_column() {
    assert!(RecallShape::preset("structural").unwrap().weight("locus") > 1.0);
    assert!(RecallShape::preset("temporal").unwrap().weight("temporal") > 1.0);
    assert!(RecallShape::preset("connection").unwrap().weight("graph") > 1.0);
    assert!(RecallShape::preset("field").unwrap().weight("coOccurrence") > 1.0);
    assert!(RecallShape::preset("preference").unwrap().weight("preference") > 1.0);
}

// --- Multi-column matrix presets ---

#[test]
fn temporal_connection_amplifies_temporal_and_co_occurrence() {
    let s = RecallShape::preset("temporal_connection").unwrap();
    // Both matrix columns amplified above neutral.
    assert!(s.weight("temporal") > 1.0);
    assert!(s.weight("coOccurrence") > 1.0);
    // No lanes excluded or anti-similar — purely additive over balanced.
    assert_eq!(s.weight("locus"), 1.0);
    assert_eq!(s.weight("bm25"), 1.0);
    assert!(s.anti_similar_lanes.is_empty());
    // No frontier override.
    assert!(s.frontier_k.is_none());
    assert!(!RecallShape::preset_description("temporal_connection").is_empty());
}

#[test]
fn field_preference_amplifies_field_fit_and_preference() {
    let s = RecallShape::preset("field_preference").unwrap();
    // Both matrix columns amplified above neutral.
    assert!(s.weight("fieldFit") > 1.0);
    assert!(s.weight("preference") > 1.0);
    // No lanes excluded or anti-similar.
    assert_eq!(s.weight("locus"), 1.0);
    assert_eq!(s.weight("temporal"), 1.0);
    assert!(s.anti_similar_lanes.is_empty());
    assert!(s.frontier_k.is_none());
    assert!(!RecallShape::preset_description("field_preference").is_empty());
}
