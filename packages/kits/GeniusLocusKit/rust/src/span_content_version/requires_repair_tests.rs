// codechi:test rit
//! Tests of the span-set repair-debt check.

use super::{requires_repair, span_content_version};
use synapsekit::vector_store::SpanVectorRow;

#[test]
fn indexed_old_or_malformed_span_sets_are_repair_debt() {
    let expected = span_content_version("legacy transcript");
    let valid = SpanVectorRow {
        index: 0,
        int8: vec![1, 2],
        scale: 0.5,
        start_word: 0,
        end_word: 2,
        content_version: expected,
    };
    assert!(!requires_repair(
        "legacy transcript",
        2,
        3,
        std::slice::from_ref(&valid),
        false
    ));
    let mut stale = valid.clone();
    stale.content_version = "old-content-hash".to_string();
    assert!(requires_repair("legacy transcript", 2, 3, &[stale], false));
    let mut wrong_dimension = valid.clone();
    wrong_dimension.int8.push(3);
    assert!(requires_repair(
        "legacy transcript",
        2,
        3,
        &[wrong_dimension],
        false
    ));
    let mut invalid_scale = valid.clone();
    invalid_scale.scale = f32::NAN;
    assert!(requires_repair(
        "legacy transcript",
        2,
        3,
        &[invalid_scale],
        false
    ));
    let mut invalid_bounds = valid.clone();
    invalid_bounds.end_word = 3;
    assert!(requires_repair(
        "legacy transcript",
        2,
        3,
        &[invalid_bounds],
        false
    ));
    assert!(requires_repair("legacy transcript", 2, 3, &[], false));
    assert!(requires_repair("legacy transcript", 2, 3, &[valid], true));
}
