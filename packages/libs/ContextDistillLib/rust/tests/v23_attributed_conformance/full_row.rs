// codechi:test zut
//! Full-row conformance on the debug7 v23.2 oracle bed.

use super::support::run_v23_full_row_conformance;

// ---------------------------------------------------------------------------
// §1 — Full-row conformance on the debug7 v23.2 oracle bed; sample30 and locomo
// are in tests/validation/v23_attributed_conformance/beds.rs
// ---------------------------------------------------------------------------

/// Full-row conformance: IntentSpanV23Attributed matches every oracle field
/// for all 7 debug7 rows.
#[test]
fn v23_attributed_full_row_conformance_debug7() {
    run_v23_full_row_conformance("debug7");
}
