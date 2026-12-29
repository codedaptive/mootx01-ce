//! Typed CognitionKit recipe execution seams shared by the selected v2 surface.
//!
//! # moot_dream
//!
//! On-demand dream tool: runs one dreaming cycle (latent-alignment proposals +
//! cycle diary) using the NeuronKit `DreamingDaemon` over the estate's live seams
//! (`EstateDreamingReader` + `EstateDreamingSink`). Returns a cycle summary.
//!
//! ## Step 1 — Matrix rebuild
//!
//! `EstateCoordinator::rebuild_derived_accelerators` feeds the unified audit log,
//! runs `MatrixTier::full_rebuild`, and registers the tier on the coordinator's
//! per-estate `matrix_tiers` map. `moot_dream` calls it before the dreaming
//! cycle, so the recall-scoring tier is current after each on-demand dream.
//!
//! ## Step 2 — Dreaming cycle
//!
//! The dreaming cycle is fully available: `EstateDreamingReader::new` snapshots the
//! estate seams through `EstateCoordinator`, `EstateDreamingSink::new` routes all
//! writes through the GLK `EstateCoordinator` verb surface (B-1 compliant), and
//! `DreamingDaemon::run_cycle` runs the seven-step tick (NEURONKIT_SPEC § 2, § 12). The
//! cycle writes ZERO recall-trace rows — B-10a is enforced by the seam design:
//! `EstateDreamingReader` reads through `coordinator.all_drawers` (no `trace_limit`)
//! and `EstateDreamingSink` writes through `coordinator.propose` /
//! `coordinator.add_diary_entry` (not the recall_scored path).
//!
//! ## Tool surface is on-demand only — by design, not by omission
//!
//! `moot_dream` deliberately exposes a single on-demand cycle: the schema
//! accepts a `now` arg and runs one cycle immediately, exactly as the
//! AutonomicGovernor does for the resident process. The `.timer`, `.event`,
//! and `.hybrid` dreaming modes (NeuronKit `DreamingTriggerMode`) are
//! RESIDENT-SCHEDULER concerns driven by the autonomic governor / SolverBandit
//! — not ARIA tool arguments.
//! Mode selection is intentionally not surfaced here; callers do not pass a
//! mode field.
//!
//! One item per file under `recipe_tools/`; this file declares them and
//! re-exports each at its `crate::recipe_tools::` path.

mod dream_associate_all_mode_max_probe_pub;
mod execute_composed_recall_typed;
mod execute_connected_recall_typed;
mod execute_precise_recall_typed;
mod execute_scoped_recall_typed;
mod execute_shaped_recall_typed;
mod execute_temporal_recall_typed;
mod execute_vague_recall_typed;
mod execute_walk_recall_typed;
mod grounding_terms;

pub(crate) use dream_associate_all_mode_max_probe_pub::DREAM_ASSOCIATE_ALL_MODE_MAX_PROBE_PUB;
pub use execute_composed_recall_typed::execute_composed_recall_typed;
pub use execute_connected_recall_typed::execute_connected_recall_typed;
pub use execute_precise_recall_typed::execute_precise_recall_typed;
pub use execute_scoped_recall_typed::execute_scoped_recall_typed;
pub use execute_shaped_recall_typed::execute_shaped_recall_typed;
pub use execute_temporal_recall_typed::execute_temporal_recall_typed;
pub use execute_vague_recall_typed::execute_vague_recall_typed;
pub use execute_walk_recall_typed::execute_walk_recall_typed;
pub use grounding_terms::grounding_terms;
