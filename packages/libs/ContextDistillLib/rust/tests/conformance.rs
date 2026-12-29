// codechi:test zit
//! Conformance tests for ContextDistillLib.
//!
//! - The retired v22 converter identity is not accepted.
//! - Full-row v23.2 conformance tests: 7 debug7 rows in v23_attributed_conformance/full_row.rs
//!   (unit) and 302 rows in validation/v23_attributed_conformance/beds.rs.
//! - Shape classification over all four beds is in validation/conformance/beds.rs.

use context_distill_lib::converter::ContextDistillConverter;

#[test]
fn retired_v22_converter_is_unavailable() {
    assert!(serde_json::from_str::<ContextDistillConverter>("\"intent_span_v22\"").is_err());
    assert_eq!(
        ContextDistillConverter::CompleteFormV6.id(),
        "complete-form@complete-form-visible-v6"
    );
}
