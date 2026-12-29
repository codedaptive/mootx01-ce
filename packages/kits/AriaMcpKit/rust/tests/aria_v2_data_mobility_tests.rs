//! The v2 data-mobility family: strict request decoding, the typed service over
//! a fake authority and lower, and the storage refusal classes.
//!
//! The tests live in `aria_v2_data_mobility_tests/`, one file per behaviour; the
//! shared helpers are in `aria_v2_data_mobility_tests/support.rs`.

mod support;
mod request_decoding;
mod service_outcomes;
mod storage_refusal_outcomes;
mod import_option_decoding;
