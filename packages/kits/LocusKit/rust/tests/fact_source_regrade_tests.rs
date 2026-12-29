//! A source re-grade reaches its facts (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE).
//! A change to any access field of a source drawer (sensitivity, exportability
//! or trust, adjective bits 6-23) re-derives those fields on every active,
//! pending or contested fact whose evidence is that source, with one audit
//! event per fact; the same happens on a device that receives the re-graded
//! drawer from a peer. A tightening also contests the source's accepted facts
//! it reaches, with a demotion event each, and a relaxation never touches them
//! (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Scope, Accepted facts). The inbound
//! seam refuses a sensitivity raw between the four tiers (LOCUSKIT_SPEC §
//! FACT_SOURCE_REGRADE, Receiver, Refusals). A re-grade never lowers a fact
//! below the access it was filed stricter than its source on this device, its
//! per-field floor (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Floor), every other
//! field following the source both ways; an arrival's floor converges with the
//! sender's (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Floor, Arrived); the facts a
//! floor holds up are counted (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Count); and
//! the upgrade repair raises laxer facts and re-derives recorded floors once
//! (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Upgrade).
//!
//! The tests live in `fact_source_regrade_tests/`, one file per behaviour; the
//! fixture, row readers, fact ids and access constants they share are in `support.rs`.

mod support;
mod local_regrade;
mod exportability_regrade;
mod peer_regrade;
mod tighten_or_relax_accepted;
mod gated_demotion;
mod regrade_event_gate;
mod regrade_event_id_vector;
mod demotion_lifecycle_table;
mod peer_accepted_copies;
mod refused_rows;
mod accepted_arrival_and_backfill;
mod arrival_under_held_source;
mod refused_regrades;
mod tighten_only_arrival;
mod floor_bits_and_regrade;
mod floor_on_arrival;
mod floor_and_demotion;
mod floor_upgrade_repair;
mod repair_re_derives_recorded_floor;
mod receivers_floor_agreement;
mod live_regrade_marks_whole_floor;
mod repair_reads_source_at_filing_time;
mod audit_trail_reading;
mod held_source_floor;
mod trail_cleared_note;
mod upgrade_marks_whole_floor;
mod upgrade_mark_exemptions;
mod mark_counts_and_refusals;
