use persistence_kit::generated_column::{GeneratedColumn, GeneratedExpression};
use persistence_kit::predicate::StoragePredicate;
use persistence_kit::schema::{
    ColumnDeclaration, IndexCollation, IndexDeclaration, SchemaDeclaration,
    TableDeclaration,
};
use persistence_kit::types::{Column, ColumnType, TypedValue};

mod associations_table;
mod container_fingerprints_table;
mod declaration;
mod open_current;
mod diary_table;
mod drawers_table;
mod encoder_models_table;
mod erasure_ledger_table;
mod fact_extractor_models_table;
mod indices;
mod keys_table;
mod kg_facts_table;
mod kit_id;
mod learned_references_table;
mod manifest_table;
mod node_bundles_table;
mod nodes_table;
mod proposals_table;
mod recall_trace_table;
mod schema_version;
mod source_catalog_table;
mod tunnels_table;

pub use declaration::schema;
pub use open_current::open_current;
pub use keys_table::keys_table;
pub use kit_id::KIT_ID;
pub use schema_version::SCHEMA_VERSION;

use associations_table::associations_table;
use container_fingerprints_table::container_fingerprints_table;
use diary_table::diary_table;
use drawers_table::drawers_table;
#[doc(hidden)]
pub use encoder_models_table::encoder_models_table;
use erasure_ledger_table::erasure_ledger_table;
#[doc(hidden)]
pub use fact_extractor_models_table::fact_extractor_models_table;
use indices::indices;
use kg_facts_table::kg_facts_table;
use learned_references_table::learned_references_table;
use manifest_table::manifest_table;
use node_bundles_table::node_bundles_table;
use nodes_table::nodes_table;
use proposals_table::proposals_table;
use recall_trace_table::recall_trace_table;
use source_catalog_table::source_catalog_table;
use tunnels_table::tunnels_table;

#[cfg(test)]
mod tests;
