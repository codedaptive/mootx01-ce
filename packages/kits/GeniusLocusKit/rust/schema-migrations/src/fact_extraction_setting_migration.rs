//! GLK estate-format 1.7 → 1.8 migration capsule.
//!
//! Fact extraction is a stored estate setting
//! (`fact_extraction`, a preferences-table setting row), off by default. Estates written
//! before format 1.8 carry no such row, so this capsule seeds it: `"off"`
//! when the key is absent, leaving any already-stored value untouched. The
//! setting's presence is then a stamped estate-format fact
//! (GENIUSLOCUSKIT_SPEC I-27).
//!
//! Migration steps (all idempotent):
//!   1. Seed `fact_extraction = "off"` only when neither the preferences table
//!      nor the estate manifest holds the key. An estate
//!      that already carries a value — including `"on"` — keeps it.
//!   2. Stamp the estate format V1_8.

mod fact_extraction_setting_migration_error;
mod fact_extraction_setting_migration_ext;

pub use fact_extraction_setting_migration_error::FactExtractionSettingMigrationError;
pub use fact_extraction_setting_migration_ext::FactExtractionSettingMigrationExt;
