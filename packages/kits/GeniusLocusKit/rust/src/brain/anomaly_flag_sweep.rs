// brain/anomaly_flag_sweep.rs
//
// Container-cohesion anomaly-flag sweep for GeniusLocusKit (§11.18,
// anomalous-flag recall prefilter; ADR-026, spec § CHESTS).
//
// Scores each drawer's mean shingle-similarity to its peers in the same
// CONTAINER (a chest, or the room itself while the room has never been
// re-binned), derives z-scores from the container's cohesion distribution,
// and sets/clears bit 26 (`is_anomalous()`) of `operational_bitmap`.
//
// Design:
//   • Container minimum size: 3 drawers (z-score not meaningful for < 3 peers)
//   • Cohesion metric: mean char-3-shingle Jaccard to all container peers
//   • Gate: z-score ≤ −threshold (low-cohesion outlier) → is_anomalous = true
//   • Default threshold: 2.0 (≈ 2σ below-mean cutoff)
//   • Derived signal: no audit event, no lifecycle/lineage field touched
//   • Incremental: a roster row per container (queue checkpoint store,
//     stream `anomaly-sweep-checkpoints`) keeps every member's exact
//     integer sum of quantised similarities to its peers (CohesionRoster).
//     A write that adds or removes a drawer costs one pass over the
//     container, not a square; the square is paid once, on a container's
//     first scoring, and a container is at most `CAPACITY` drawers, so it
//     is bounded. A container at or above capacity is not scored: its room
//     is owed a re-bin (chest_rebin.rs) instead.
//   • Retained owed set: the containers owed a scoring are listed from the
//     tree once per open and kept on the coordinator (`anomaly_sweep_owed`);
//     the audit fold and the dirty marks add to the set, a scored container
//     leaves it at settle, so no batch lists the whole estate.
//   • Fallback: a member whose old content cannot be recovered (expunged,
//     or a digest that no longer matches) rescores the container whole and
//     replaces the roster.
//   • Idempotent: skip-write when bit is already in the correct state
//
// SubstrateML provides `AnomalyDetection::z_score`,
// `shingle_similarity` and `CohesionRoster`.
//
// GOLDEN PIN: the planted-outlier fixture in
// `tests/anomaly_sweep_duty_parity.rs` asserts that a known outlier
// container produces exactly 1 flagged drawer.

mod anomaly_container;
mod anomaly_sweep_default_threshold;
mod anomaly_sweep_min_room_size;
mod anomaly_sweep_owed;
mod anomaly_sweep_owed_by_handle;
mod anomaly_sweep_score;
mod anomaly_sweep_work;
mod containers_of;
mod content_digest;
mod estate_coordinator_anomaly_sweep_listed_work;
mod estate_coordinator_owe_anomaly_sweep_container;
mod estate_coordinator_owed_containers;
mod estate_coordinator_sweep_batch;
mod resolve_room_names;
mod roster_id;
mod roster_rows;
mod score_container;

pub use anomaly_container::AnomalyContainer;
pub use anomaly_sweep_default_threshold::ANOMALY_SWEEP_DEFAULT_THRESHOLD;
pub use anomaly_sweep_min_room_size::ANOMALY_SWEEP_MIN_ROOM_SIZE;
pub use anomaly_sweep_owed::AnomalySweepOwed;
pub use anomaly_sweep_owed_by_handle::AnomalySweepOwedByHandle;
pub use anomaly_sweep_score::anomaly_sweep_score;
pub use anomaly_sweep_work::AnomalySweepWork;
pub(crate) use containers_of::containers_of;
pub(crate) use content_digest::content_digest;
pub(crate) use resolve_room_names::resolve_room_names;
pub(crate) use roster_id::roster_id;
pub(crate) use roster_rows::mark_container_dirty;
pub use score_container::score_container;
