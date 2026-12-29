//! GLK estate-format 1.8 → 1.9 migration capsule.
//!
//! The five remaining estate preferences (`consolidation`,
//! `contradiction_sweep`, `cross_encoder_routing`, `maintenance`,
//! `adaptive_recall`) follow an opt-out model: on by default. The recall rating ledger (`recall_ratings`) is a stored estate
//! table. Estates written before format 1.9 carry neither, so this capsule
//! seeds each absent preference as `"on"`, leaves any stored value untouched,
//! and creates the empty rating table. Both become stamped estate-format facts
//! (GENIUSLOCUSKIT_SPEC I-28).
//!
//! Migration steps (all idempotent):
//!   1. Seed each preference when absent: for every `EstatePreferenceKey`
//!      except `FactExtraction` (seeded by the 1.7 → 1.8 capsule), write
//!      `"on"` to the preferences table only when neither the table nor the
//!      estate manifest holds a value for the key.
//!   2. Create the `recall_ratings` table when absent by applying LocusKit's
//!      `recall_rating::recall_ratings_schema()` — the one declaration of the
//!      table, the same value `DrawerStoreCore` applies on first use on a
//!      fresh estate — through the storage schema ladder.
//!   3. Stamp the estate format V1_9.

mod preference_seed_keys;
mod preference_seed_migration_error;
mod preference_seed_migration_ext;
mod recall_ratings_schema_declaration;

pub use preference_seed_keys::preference_seed_keys;
pub use preference_seed_migration_error::PreferenceSeedMigrationError;
pub use preference_seed_migration_ext::PreferenceSeedMigrationExt;
pub use recall_ratings_schema_declaration::recall_ratings_schema_declaration;
