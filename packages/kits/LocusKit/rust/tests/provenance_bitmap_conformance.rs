//! Cookbook §2.5 + §2.8 verification-table conformance gate for the
//! Drawer provenance bitmap constants LocusKit owns: SourceType,
//! Channel (provenance bitmap §2.5 bits 6–11),
//! Confirmation, Confidence, Sensitivity, EnrichmentStatus.
//!
//! Cookbook §2.8: "Implementations MUST surface this table as an
//! automated conformance test that fails when a source constant
//! deviates from spec." When this test fails, the failure message
//! names the specific (constant, expected, actual) triple so the diff
//! against the cookbook is immediate.
//!
//! The tests live under `provenance_bitmap_conformance/`, one file per axis and one for the composite.

mod source_type;
mod channel;
mod confirmation;
mod confidence;
mod sensitivity;
mod enrichment_status;
mod composite;
