//! Offline 1.10 to 1.11 derivation schema capsule. Historical fact rows keep
//! their old visibility and provenance; no binding is inferred or backfilled.

mod display_for_fact_derivation_migration_error;
mod fact_derivation_migration_error;
mod migrate_fact_derivations;

pub use fact_derivation_migration_error::FactDerivationMigrationError;
pub(crate) use migrate_fact_derivations::migrate_fact_derivations;
