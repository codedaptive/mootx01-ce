//! Offline 1.14→1.15: LocusKit schema v22, `kg_facts.template_bitmap`
//! (ADR-037). Applies the LocusKit ladder (the v21 → v22 hop adds the column at
//! 0 on every existing fact; no fact is rewritten), re-stamps the composite
//! schema at the frozen 1.15 composite (`pre_quality_rank_composite_schema`
//! through `historical_migration_schema`, so the Locus and derivation tables
//! keep their owners' layouts; the 1.15 → 1.16 capsule moves it on), and
//! stamps 1.15 last so an interrupted run retries the same idempotent steps.

mod migrate_template_mask;
mod template_mask_migration_error;

pub use migrate_template_mask::migrate_template_mask;
pub use template_mask_migration_error::TemplateMaskMigrationError;
