// codechi:test zit
// (e) frontierK override and the RecallShape accessors.

use std::collections::HashMap;

use genius_locus_kit::recall::RecallShape;

use super::{estate_with_drawers, CONTENTS};
use super::support::{hybrid_req, NOW};

// (e) frontierK override: applied verbatim within the envelope, clamped outside.
#[test]
fn frontier_k_override_applied_and_clamped() {
    let (coord, h, _) = estate_with_drawers(&CONTENTS);
    let query = "mango fruit recall";

    // Default (limit 10): computed frontier_k = min(max(40, 64), 256) = 64.
    let def = coord
        .recall_scored(&h, hybrid_req(query, None), NOW + 1)
        .expect("recall default");
    assert_eq!(def.plan.frontier_k, 64, "default frontier_k for limit 10 is 64");

    let wide = coord
        .recall_scored(&h, hybrid_req(query, Some(RecallShape::new(HashMap::new(), Some(200)))), NOW + 1)
        .expect("recall wide");
    assert_eq!(wide.plan.frontier_k, 200, "frontier_k override 200 must be applied");

    let clamped_high = coord
        .recall_scored(&h, hybrid_req(query, Some(RecallShape::new(HashMap::new(), Some(10_000)))), NOW + 1)
        .expect("recall clamped high");
    assert_eq!(clamped_high.plan.frontier_k, 256, "override above ceiling clamps to 256");

    let clamped_low = coord
        .recall_scored(&h, hybrid_req(query, Some(RecallShape::new(HashMap::new(), Some(1)))), NOW + 1)
        .expect("recall clamped low");
    assert_eq!(clamped_low.plan.frontier_k, 64, "override below floor clamps to 64");
}

// RecallShape unit behaviour: weight() defaults to 1.0; effective_frontier_k clamps.
#[test]
fn recall_shape_accessors() {
    let mut w = HashMap::new();
    w.insert("bm25".to_string(), -2.0);
    w.insert("locus".to_string(), 0.0);
    let shape = RecallShape::new(w, Some(5_000));
    assert_eq!(shape.weight("bm25"), -2.0);
    assert_eq!(shape.weight("locus"), 0.0);
    assert_eq!(shape.weight("hamming"), 1.0, "absent lane key defaults to 1.0");
    assert_eq!(shape.weight("dense:minilm-v6"), 1.0, "absent dense key defaults to 1.0");
    assert_eq!(shape.effective_frontier_k(64), 256, "5000 clamps to ceiling 256");
    assert_eq!(
        RecallShape::new(HashMap::new(), None).effective_frontier_k(128),
        128,
        "None override returns the engine default unchanged"
    );
    assert_eq!(
        RecallShape::new(HashMap::new(), Some(10)).effective_frontier_k(128),
        64,
        "10 clamps up to floor 64"
    );
}
