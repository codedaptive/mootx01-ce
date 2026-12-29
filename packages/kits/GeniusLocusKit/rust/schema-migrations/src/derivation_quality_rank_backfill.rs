//! Fills `derivation_results.quality_rank` (GeniusLocusKitDerivations v2) for
//! every result an acceptance pointer names, from that pointer's own
//! `quality_rank`. `commit` writes both values together once an estate is at
//! format 1.16, so after this pass every accepted result carries the rank its
//! acceptance gave it. A result this device only retained before 1.16 has no
//! recorded rank and stays NULL. The receiver still tries it as a survivor,
//! after the ranked ones (`DerivationStore::restore_candidates`).
//!
//! Pointers are paged in pointer-ID order. The pass writes only the rank
//! column. `quality_rank` is excluded from sync, so nothing reaches peers.
//! Idempotent: a second pass backfills nothing. An estate before
//! GeniusLocusKitDerivations v2 (the 1.15 → 1.16 capsule has not run) or
//! without derivations has nothing to do. Runs on every `mootx01 upgrade`,
//! after the 1.1.x line's steps and before canonical payload convergence.

mod backfill_derivation_quality_ranks;
mod derivation_quality_rank_backfill_error;
mod derivation_quality_rank_backfill_report;

pub use backfill_derivation_quality_ranks::backfill_derivation_quality_ranks;
pub use derivation_quality_rank_backfill_error::DerivationQualityRankBackfillError;
pub use derivation_quality_rank_backfill_report::DerivationQualityRankBackfillReport;
