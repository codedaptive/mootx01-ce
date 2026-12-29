// codechi:test zut
//! Tests for `dense_lane_dark`.

use super::dense_lane_dark;

/// Truth table for `dense_lane_dark`. A registered span stage must read as
/// not dark, or its semantic signal is silently discarded.
#[test]
fn dense_lane_dark_is_the_absence_of_the_span_stage() {
    // The span stage is the one dense provider: no stage means lexical-only.
    assert!(dense_lane_dark(false), "no stage -> lexical-only");
    assert!(!dense_lane_dark(true), "stage present -> semantic signal");
}
