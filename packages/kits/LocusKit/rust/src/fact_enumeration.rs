//! Canonical fact payload storage. The canonical row is deliberately separate
//! from the KGFact triple and the operational assertion bitmap.
use crate::error::LocusKitError;
use crate::fact_query::KGFactCanonicalValue;
use crate::kg_fact_operational::KGAssertionKind;
use persistence_kit::{
    ColumnDeclaration, ColumnType, IndexDeclaration, RowStore, SchemaDeclaration,
    StorageError, TypedValue,
};
use std::collections::BTreeMap;

mod fact_canonical_value_store;
mod fact_canonical_value_store_schema;
mod fact_canonical_value_store_payload;
mod fact_canonical_value_store_values;
mod recogniser;
mod recogniser_structure;
mod recogniser_scalars;

pub use fact_canonical_value_store::FactCanonicalValueStore;
use recogniser::Recogniser;
