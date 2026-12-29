//! The `kgf-finders-v2` package and the finder router over it, from the shared
//! `Tests/Conformance/kgf_finders_v2.json` vector (Swift:
//! `Tests/FactExtractionKitTests/FactFinderPackageConformanceTests.swift`); the
//! members run over stub runtimes, so no model loads. The package-rule cases,
//! the two-variant package, the pooling vector and the router over the seed
//! record are in the integration group
//! (`tests/integration/fact_finder_package_integration.rs`).

mod installed_library;
mod level_map;
mod members;
mod router_reference;
mod support;
