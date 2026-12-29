// estate_maintenance_sink.rs — production MaintenanceProposalSink adapter over the GLK coordinator.
//
// Production adapter that implements `MaintenanceProposalSink` over a
// borrowed `EstateCoordinator` and the estate's handle. Its writes are the
// `MaintenanceProposalSink` rows of the write-seam table under
// NEURONKIT_SPEC § 4 I-1:
//
//   - `propose` — a drawer-target proposal (decay, tombstone, enrichment, discipline violation)
//      goes through GLK `propose`. An audit-integrity or by-reference-drift
//      proposal targets the estate's own state, so it goes through GLK
//      `propose_system_state` under a deterministic id (SPEC C-4 for the
//      audit ones).
//
//   - `record_cycle_diary` — writes a DiaryEntry row through GLK
//      `add_whole_diary_entry`, translating the cycle-local
//      `MaintenanceDiaryEntry` struct to the full `locus_kit::DiaryEntry`.
//
//   - `update_enrichment_status` — the Q-ID retry's provenance flip goes
//      through GLK `update_enrichment_status`.
//
// ── Write error handling ─────────────────────────────────────────────
// `propose` returns the failure to the daemon (which then leaves the key
// unproposed for the next cycle); `record_cycle_diary` and
// `update_enrichment_status` are infallible. Every write failure is also
// captured in `write_errors` so callers can inspect them after a cycle.
//
// ── Architecture note ────────────────────────────────────────────────
// Lives in NeuronKit because it implements a NeuronKit trait. Every write goes
// through the GLK coordinator.

mod maintenance_kind_to_glk;
#[cfg(test)]
mod maintenance_kind_to_glk_tests;
mod is_system_state_kind;
mod estate_maintenance_sink_impl;
mod maintenance_proposal_sink_for_estate_maintenance_sink;

use genius_locus_kit::{EstateCoordinator, EstateHandle};

/// Production adapter that binds `MaintenanceProposalSink` to a live estate
/// through its GLK coordinator.
///
/// Borrows the coordinator for one cycle and holds the estate's handle and a
/// deterministic `now` (epoch milliseconds) for proposal and diary
/// timestamps. Accumulates every write error in `write_errors`; `propose` also
/// returns its error to the caller.
///
/// Diary row IDs are generated deterministically: `maintenance-<now>-<counter>`,
/// where `now` is epoch milliseconds and `counter` increments per diary write.
/// System-state proposal IDs are `maintenance-<now>-<target>`. This satisfies
/// the substrate's non-empty ID requirement and the fleet determinism rule (no
/// RNG inside engines).
pub struct EstateMaintenanceSink<'a> {
    coord: &'a EstateCoordinator,
    handle: EstateHandle,
    /// Deterministic timestamp for proposal and diary rows (epoch
    /// milliseconds). Passed at construction; not derived from the system clock.
    now: i64,
    /// Per-instance write counter, used to generate unique deterministic IDs.
    id_counter: u64,
    /// Accumulated write errors from every write. Empty on success.
    pub write_errors: Vec<String>,
}
