// codechi:test zit
// recall_shape_float_metric_parity.rs
//
// Unit tests for RecallShape.float_metric: the cosine default and verbatim
// storage of caller-supplied metric strings.
//

use std::collections::HashMap;

use genius_locus_kit::recall::RecallShape;

// MARK: (a) DEFAULT

/// RecallShape::new must initialise float_metric to "cosine".
#[test]
fn new_initialises_float_metric_to_cosine() {
    let shape = RecallShape::new(HashMap::new(), None);
    assert_eq!(shape.float_metric, "cosine",
        "RecallShape::new must initialise float_metric to 'cosine'");
}

/// with_float_metric builder stores the string verbatim.
#[test]
fn with_float_metric_stores_verbatim() {
    let shape = RecallShape::new(HashMap::new(), None)
        .with_float_metric("l2");
    assert_eq!(shape.float_metric, "l2");

    let shape2 = RecallShape::new(HashMap::new(), None)
        .with_float_metric("dot");
    assert_eq!(shape2.float_metric, "dot");
}

/// Unknown metric string is stored verbatim — degradation is at the read site
/// (float_metric_for in coordinator/float_metric_for.rs), not in the struct itself.
#[test]
fn unknown_metric_stored_verbatim() {
    let shape = RecallShape::new(HashMap::new(), None)
        .with_float_metric("xyz");
    assert_eq!(shape.float_metric, "xyz",
        "RecallShape must store unknown float_metric strings verbatim");
}

/// Empty metric string stored verbatim.
#[test]
fn empty_metric_stored_verbatim() {
    let shape = RecallShape::new(HashMap::new(), None)
        .with_float_metric("");
    assert_eq!(shape.float_metric, "");
}
