use serde::{Deserialize, Serialize};
use persistence_kit::{Column, RowStore, Storage, StoragePredicate, TypedValue};
use crate::error::LocusKitError;
use crate::fact_derivation_acceptance_source::FactDerivationAcceptanceSource;
use crate::{drawer_store::DrawerStore, kg_fact::KGFact};
use persistence_kit::{ColumnDeclaration as C, IndexDeclaration, SchemaDeclaration, TableDeclaration};

mod fact_derivation_binding_struct;
mod fact_derivation_binding_inherent;
mod fact_derivation_publication_context;
mod fact_derivation_publication_context_inherent;
mod fact_derivation_source_guard;
mod fact_derivation_publication_decision;
mod fact_derivation_acceptance_writer;
mod fact_derivation_binding_store;
mod fact_derivation_binding_store_schema;
mod fact_derivation_binding_store_publication;

pub use fact_derivation_binding_struct::FactDerivationBinding;
pub use fact_derivation_publication_context::FactDerivationPublicationContext;
pub use fact_derivation_source_guard::FactDerivationSourceGuard;
pub use fact_derivation_publication_decision::FactDerivationPublicationDecision;
pub use fact_derivation_acceptance_writer::FactDerivationAcceptanceWriter;
pub use fact_derivation_binding_store::FactDerivationBindingStore;

#[cfg(test)]
mod test_support;

/// B1 and B2 of the declared-reads gates: a DrawerStore open attaches
/// LocusKit's side declarations (this binding table's among them) with
/// `open_existing` when the ledger carries them at their declared version,
/// and attaches none on a bare estate. They live here, not in `tests/`,
/// because a DrawerStore over an arbitrary `Storage`
/// (`InMemoryDrawerStore::with_dyn_storage`) exists only in the crate's own
/// test build. B3 and B4 are in `tests/declared_side_schemas_tests.rs`.
#[cfg(test)]
mod side_declaration_attach_tests;
