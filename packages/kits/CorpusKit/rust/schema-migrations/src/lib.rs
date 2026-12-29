mod bootstrap_component_ledger;
mod component_tables_exist;
mod corpus_schema_upgrade_error;
mod former_kit_ids;
#[doc(hidden)]
pub mod legacy_profiles;
mod migrate_admitted;
mod migrate_basis_meta;
mod migrate_corpus_bundle;
mod migrate_provider_counts;
#[cfg(feature = "standalone-passages")]
mod passages_are_bound;
mod prepare_ledger;
mod recorded_declarations;
mod refuse_postgres_corpus_upgrade;
#[doc(hidden)]
pub mod split_components;
mod upgrade_corpus_schema;
mod upgrade_profiles;

pub use corpus_schema_upgrade_error::CorpusSchemaUpgradeError;
pub use upgrade_corpus_schema::upgrade_corpus_schema;
