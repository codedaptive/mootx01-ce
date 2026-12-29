//! The `kgf-finders-v2` package tests that write real packages to a temporary
//! directory and load them: the `package` section of the shared
//! `Tests/Conformance/kgf_finders_v2.json` vector (one case per package rule,
//! run by both ports; Swift:
//! `Tests/Integration/FactExtractionKitIntegrationTests/FactFinderPackageIntegrationTests.swift`),
//! the two-variant package, the vector's `pooling` section and the router over
//! the seed record. The members run
//! over stub runtimes, so no model loads. The vector helpers (`support.rs`) are copies of the unit test's
//! (`tests/fact_finder_package_conformance/support.rs`): the two test programs share
//! no source.

mod finder_loop;
mod member_runtime;
mod package_rules;
mod pooling;
mod seed_record;
mod support;
mod two_variant;

pub(super) use support::{package, package_vector, stub};
