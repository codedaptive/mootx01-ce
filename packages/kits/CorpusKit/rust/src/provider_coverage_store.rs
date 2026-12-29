// provider_coverage_store.rs: the module index of the per-provider coverage checkpoints.
//! Per-provider coverage checkpoints.
//!
//! The content checkpoint (`corpus_index_state`) records that a Drawer's
//! structural derivations reflect a (revision, digest, index_version); it
//! says NOTHING about which embedding providers cover the Drawer under
//! which basis generation. This table adds that dimension: one row
//! per (content, provider) recording the BASIS DIGEST the provider's
//! stored vectors were produced under.
//!
//! Contracts:
//!   - a coverage row is written AFTER the provider's vector rows for that
//!     content are durably upserted — a cursor/progress figure may LAG
//!     coverage, but coverage never overstates the vectors table;
//!   - coverage is the resume authority for provider backfill: the missing
//!     set is (indexed content) minus (covered under the CURRENT basis
//!     digest), so a crashed backfill continues exactly where the durable
//!     rows stopped, and a basis-digest mismatch re-covers precisely the
//!     stale (content, provider) pairs;
//!   - rows carry NO text and are rebuildable derived state.

mod corpus_provider_coverage_store;
mod coverage_reads;
mod coverage_clears;

pub use corpus_provider_coverage_store::CorpusProviderCoverageStore;
