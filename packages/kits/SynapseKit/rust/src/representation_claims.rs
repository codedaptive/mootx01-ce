//! Executable representation-ownership manifest (GLK shared-content 1.1).
//!
//! The `vectors` table has no lane-owner field, and GLK and CorpusKit
//! already use overlapping model IDs — so "same model ID" is NOT proof of
//! ownership, and a Drawer-keyed vector may be a shared representation
//! consumed by several lanes. This ledger records, per REPRESENTATION KEY
//! (model_id, model_version, vector_index), which consumers produced or
//! consume that representation:
//!
//!   - one claimant → EXCLUSIVE: the consumer may delete its rows by
//!     exact key;
//!   - several claimants → SHARED: deleting one consumer's index releases
//!     that consumer's claim only, and a vector row may be deleted only
//!     when no retained lane still claims the representation.
//!
//! Deliberately a CONSUMER LEDGER — not a payload copy, not a
//! lane-specific ID scheme, not a model-ID naming convention.

use crate::error::SynapseKitError;
use persistence_kit::{
    Column, ColumnDeclaration, IndexDeclaration, SchemaDeclaration, StoragePredicate, Storage,
    TableDeclaration, TypedValue, RowStore,
};
use std::collections::BTreeMap;
use std::sync::Arc;
mod claim_queries;
mod claim_writes;
mod claims_schema;
mod vector_representation_key;
#[cfg(test)]
mod tests;

pub use vector_representation_key::VectorRepresentationKey;

/// Durable consumer-claims ledger over vector representations.
pub struct VectorRepresentationClaims {
    storage: Arc<dyn Storage>,
    admission: Arc<crate::vector_store::ShadowAdmission>,
}
