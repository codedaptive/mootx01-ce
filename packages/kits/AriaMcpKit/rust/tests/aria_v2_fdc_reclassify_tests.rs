//! Tests for the v2 `moot_reclassify_fdc` write path.
//!
//! Every test drives the tool through the live v2 route:
//!
//!   Dispatcher::handle → surface::execute → data_mobility_lower/direct_data_mobility_lower_v2_data_mobility_lower.rs::reclassify_fdc
//!
//! The tests live in `aria_v2_fdc_reclassify_tests/`; `support.rs` holds the
//! dispatcher-call helpers and the stale-drawer seed.

mod support;
mod dry_run_and_apply;
mod floor_stamp;
mod determinism;
mod compact_text;
mod argument_refusals;
