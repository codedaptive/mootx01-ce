//! Offline 1.15→1.16: GeniusLocusKitDerivations schema v2,
//! `derivation_results.quality_rank`. Applies the derivation ladder (the
//! v1 → v2 hop adds the column, NULL on every existing result; no result is
//! rewritten), re-stamps the composite schema at the current sum, and stamps
//! 1.16 last so an interrupted run retries the same idempotent steps. The rank
//! of a result an acceptance pointer names is filled by the separate upgrade
//! step `backfill_derivation_quality_ranks`.

mod derivation_quality_rank_migration_error;
mod migrate_derivation_quality_rank;

pub use derivation_quality_rank_migration_error::DerivationQualityRankMigrationError;
pub use migrate_derivation_quality_rank::migrate_derivation_quality_rank;
