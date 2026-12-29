#![cfg(feature = "migration-v1-16-to-v1-17")]
//! The 1.16 → 1.17 grant wire-form hop.
//!
//! The conversions are pinned by the `legacy` cases of the shared vectors
//! (`Tests/Conformance/grant_wire_form_vectors.json`). The signature tests sign
//! a grant the way `issue_grant` does, store it in each pre-1.17 form, run the
//! hop and verify the signature over the grant read back, with the
//! `convergence_kit::verify_signature` call federation makes.

mod chain;
mod hop;
mod signatures;
mod support;
mod vectors;
