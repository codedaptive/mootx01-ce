//! Dataset path-security coverage through the selected-v2 public dispatcher.
//!
//! The tests live in `aria_v2_dataset_security_live_tests/`, one file per
//! behaviour; the shared helpers are in `aria_v2_dataset_security_live_tests/support.rs`.

mod support;
mod csv_path_security;
mod selected_dataset_lifecycle;
mod nonfinite_inline_text;
mod csv_numeric_inference;
mod int_hint_bounds;
mod float_predicate_exactness;
