//! fact_extraction_cycle_tests.rs — decision-gate tests for signal 14.
//!
//! These tests cover the two public functions that compose signal 14:
//!
//! - `build_fact_extraction_cycle`: unavailable assets → None while Off
//! - `activate_and_build_extraction_cycle`: On + stub extractor → Some
//! - `build_fact_extraction_cycle`: On + no config paths → None
//! - `build_fact_extraction_cycle`: provider selector + settings paths
//!
//! The On-path gate calls the testable seam
//! `activate_and_build_extraction_cycle` with a stub `FactExtractor` so that
//! no real model assets are required. The seam holds the estate-setting
//! decision, the `activate_fact_extractor` call, and the cycle closure.
//!
//! The no-model gate calls `build_fact_extraction_cycle` with
//! On + a scratch config.json that carries no `fact_extraction` block. This
//! is the common case in the field — most installs have no model on disk.
//!
//! Where a test carries a "Goes red when" note, it names what would have to break for the test to go red.

mod stub_extractor;

mod missing_assets;
mod activation_seam;
mod nuextract_selection;
