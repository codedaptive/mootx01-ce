// schema_profile.rs: the module index of the operating-profile schema declarations and configuration validation.
//! Explicit operating-profile schema declarations, and operating-mode and index-unit-policy
//! validation.
//!
//! Each table belongs to one component declaration, which creates it under its own kit ID. A
//! profile is a list of components plus a declaration of its own that has no tables and records
//! the profile version, the sum of its component versions. An open takes the components in
//! order, then the profile.
//!
//! STANDALONE — CorpusKit owns canonical documents (`corpus_documents` +
//! change journal), the sync engine state, the derived tables and `corpus_index_state`. When
//! passage indexing is enabled the open also takes `CorpusPassagesStore` (`corpus_passages`,
//! token-budgeted UTF-8 RANGES; no verbatim text), which is not a component of the profile.
//!
//! ATTACHED — LocusKit Drawers are canonical; the components carry
//! ONLY rebuildable derived state keyed by canonical content ID:
//! corpus_index_state + corpus_bitmap_generation, corpus_provider_coverage,
//! corpus_provider_configuration, iix_termfreqs + iix_doclens,
//! corpus_provider_basis + corpus_provider_basis_meta, and the
//! corpus_provider_counts tables. `attached_excluded_tables` lists the tables
//! they must never declare.
//!
//! Both profiles hold the iix_* tables in the estate storage, where
//! `InvertedIndexStore` reads and writes them in both ports, so each port
//! opens the other's fixtures.

mod attached_components;
mod attached_declaration;
mod attached_excluded_tables;
mod corpus_content_configuration;
mod corpus_index_unit_policy;
mod corpus_operating_mode;
pub(crate) mod corpus_profiles;
mod inverted_index_declaration;
mod profile_version;
mod standalone_components;
mod standalone_declaration;
#[cfg(test)]
pub(crate) mod test_profile_store;

pub use attached_components::attached_component_declarations;
pub use attached_declaration::attached_declaration;
pub use attached_excluded_tables::attached_excluded_tables;
pub use corpus_content_configuration::CorpusContentConfiguration;
pub use corpus_index_unit_policy::CorpusIndexUnitPolicy;
pub use corpus_operating_mode::CorpusOperatingMode;
pub use inverted_index_declaration::inverted_index_declaration;
use profile_version::profile_version;
pub use standalone_components::standalone_component_declarations;
pub use standalone_declaration::standalone_declaration;
