//! Offline 1.12 to 1.13 canonical-fact schema capsule.

mod fact_canonical_value_migration_error;
mod migrate_fact_canonical_values;

pub use fact_canonical_value_migration_error::FactCanonicalValueMigrationError;
pub use migrate_fact_canonical_values::migrate_fact_canonical_values;
