//! LOCUSKIT_SPEC § B-8c reader agreement. An undeclared raw on an adjective axis decodes
//! to the fail-closed case of that axis: an undeclared state raw is in no
//! cluster the readers admit, an undeclared sensitivity raw reads as Secret,
//! and an undeclared trust raw is refused at the S-1 accept gate (that gate is
//! checked in `adjective_fail_closed_decode_tests/accept_gate.rs`).
//!
//! These tests drive the shipped readers and check what each one admits
//! against the SPEC's expected sets, written out here rather than derived
//! from the decoder, so a reader that disagrees with the SPEC fails:
//!
//! - recall's state-cluster filters (`CurrentlyBelieve`, `UsedToBelieve`,
//!   `KnewOnceAndErased` and their `StateInCluster` forms; LOCUSKIT_SPEC § 5,
//!   The recall filters and the typed accessors).
//! - recall's sensitivity ceilings, default and explicit (LOCUSKIT_SPEC § 5,
//!   The per-axis read-up rule).
//! - the fact query's `max_fact_sensitivity` ceiling.
//! - the status count of visible, bulk-exportable drawers (LOCUSKIT_SPEC
//!   § STATUS_COUNTS).
//!
//! The `sp4_*` tests cover the liveness readers (LOCUSKIT_SPEC § 5,
//! Liveness). Each seeds one row per state raw 0 to 63, so the declared raws and
//! every undeclared raw are checked, then checks one reader against the SPEC
//! set: Cluster A (raws 0-3) is the only living set, and every other state raw
//! reads as raw 32 (retired).
//!
//! - store listing and counts (`all_kg_facts`, `kg_facts_for_drawer`,
//!   `count_status_kg_facts`).
//! - the fact query, for the fact's own state and for its source's state.
//! - `Drawer::is_fact_extraction_source` and the extraction-debt read.
//! - encoder activation's clear of bit 14 on living facts.
//! - the inbound `device_local_bits` rule for `kg_facts`.
//! - fact-vector debt and retired-fact holders.
//! - the derivation filter's source guard.
//! - `living_successor_in_lineage`.
//!
//! The SQLite fixtures sit in a `ScratchDir`. The fact query uses the in-memory
//! store, as `p11_fact_query_tests/support.rs` does, so it needs no temp directory.
//!
//! The tests live under `r122_reader_agreement_tests/`, one file per reader; the shared
//! fixtures and the SPEC-set comparison are in `support.rs`.

mod support;
mod state_cluster_filters;
mod sensitivity_ceilings;
mod fact_query_ceiling;
mod status_count;
mod sp4_listing;
mod sp4_fact_query;
mod sp4_extraction_source;
mod sp4_activation;
mod sp4_inbound;
mod sp4_vector_debt;
mod sp4_derivation_filter;
mod sp4_living_successor;
