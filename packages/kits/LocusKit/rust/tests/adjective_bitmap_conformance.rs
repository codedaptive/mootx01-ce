//! Cookbook §2.8 verification-table conformance gate for the
//! adjective-bitmap constants LocusKit owns: AdjectiveSensitivity,
//! AdjectiveExportability, Trust, and State.
//!
//! Cookbook §2.8: "Implementations MUST surface this table as an
//! automated conformance test that fails when a source constant
//! deviates from spec." When this test fails, the failure message
//! names the specific (constant, expected, actual) triple per §2.8 row
//! so the diff against the cookbook is immediate. The table locks the
//! constants in place: any drift from cookbook §2.8 fails this test.
//!
//! The tests live in `adjective_bitmap_conformance/`, one file per axis, bit or composite.

mod state;
mod sensitivity;
mod exportability;
mod trust;
mod composite;
mod dreaming_recalc_required;
