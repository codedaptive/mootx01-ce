//! Declared-state liveness sweep (spotlight-parse-defects-2, Rust port).
//!
//! Each reader below is driven through the public path production uses, over
//! every state raw 0..64, and its observed live set is asserted against the
//! contract set exactly. The contract reads liveness through LocusKit's typed
//! decode only:
//!
//! - Cluster A = {0, 1, 2, 3} (`State::is_cluster_a`, Drawer::is_currently_believed).
//! - 16 is superseded. A16 = Cluster A plus 16 (`Drawer::is_fact_extraction_source`).
//! - 17 decayed, 18 withdrawn, 19 expired, 32 rejected, 33 tombstoned.
//! - Every other raw in 0..64 is undeclared and decodes to `Rejected`.
//!
//! A test that fails names the raws that disagree with the contract. The
//! control tests (`*_control_*`) prove the fixture reaches the lane under test,
//! so an empty observed set is read as a real answer and not a dark lane.

mod g12_fact_coverage;
mod g13_outbound_permit;
mod g1_vague_recall;
mod g2_fold_targets;
mod g2_shadowing;
mod g3_similar_recall;
mod g4_composed_revisions;
mod g6_fact_vector_reclaim;
mod int_max_limit;
mod support;
