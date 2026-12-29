//! True consolidation (SPEC_CONSOLIDATION_VAGUE_RECALL §3, §5) —
//! configuration and report types. The sweep itself lives on
//! `EstateCoordinator` (coordinator/consolidation_sweep.rs).
//!
//! Covenant invariants (§3.3/§6): constituents are NEVER superseded and
//! never leave the index — the evaluator tier filter is the only exclusion
//! mechanism; consolidation runs only from maintenance windows (D9), never
//! inline with capture, and every sweep is bounded.

mod consolidation_config;
mod consolidation_subject_pipeline;
mod consolidation_sweep_report;
mod vague_recall_result;
mod vague_subject;

pub use consolidation_config::ConsolidationConfig;
pub use consolidation_subject_pipeline::CONSOLIDATION_SUBJECT_PIPELINE;
pub use consolidation_sweep_report::ConsolidationSweepReport;
pub use vague_recall_result::VagueRecallResult;
pub use vague_subject::vague_subject;
