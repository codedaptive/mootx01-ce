//! A classifier negative is an accepted qualification, not an empty extraction.

mod checkpoint_exclusions_current;
#[allow(clippy::module_inception)]
mod fact_qualification_derivation;
mod publish;
mod publish_scope;

pub(crate) use fact_qualification_derivation::FactQualificationDerivation;

// The commit-state sweep below reads these through `use super::*`.
#[cfg(test)]
use std::{collections::BTreeMap, sync::Arc};
#[cfg(test)]
use fact_extraction_kit::{FactQualificationPolicy, FactQualifier};
#[cfg(test)]
use persistence_kit::{Column, StoragePredicate as P, TypedValue as V};
#[cfg(test)]
use crate::derivations::DerivationDisposition;

// The commit-gate state sweep drives the crate-private `publish_negative` route, so it is
// wired here as a sibling file rather than placed in the integration tests.
#[cfg(test)]
#[path = "fact_qualification_commit_state_sweep_tests.rs"]
mod commit_state_sweep_tests;

#[cfg(test)]
mod scoped_receipt_test_support;

#[cfg(test)]
mod scoped_receipt_tests;

#[cfg(test)]
mod scoped_negative_tests;

/// The whole-source qualification work key's injective encoding: the
/// shared fixture `P14-qualification-work-key.json` pins its bytes in both
/// ports, and a seeded property test shows that the bytes decode back to exactly
/// their inputs, so two different inputs never share a key.
#[cfg(test)]
mod work_key_tests;
