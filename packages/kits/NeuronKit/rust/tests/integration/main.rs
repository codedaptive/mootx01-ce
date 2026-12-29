//! Integration-group program for NeuronKit tests that join real kit components:
//! GeniusLocusKit estate readers and the dreaming-state gate with its real store.
//! Run with GROUP=integration; the unit run (tests/main.rs) does not select it.

#[path = "../dreaming_state_save_gate_test_support.rs"]
mod dreaming_state_save_gate_test_support;
mod dreaming_state_save_gate_public_tests;
mod estate_dreaming_reader_rows;
mod dreaming_alpha_declared_estate;
mod maintenance_scan_surfaces;
#[path = "../governor_graph_analytics_support.rs"]
mod governor_graph_analytics_support;
mod graph_analytics_tunnel_retire_tests;
mod governor_through_glk_tests;
mod governor_background_kg_fact_read_tests;
mod topology_snapshot_support;
mod governor_signature_refusal_tests;
mod topology_snapshot_containment_tests;
mod topology_snapshot_dead_drawer_tests;
mod topology_snapshot_node_write_tests;
mod estate_maintenance_sink_tests;
mod estate_manifest_policy_store_tests;
mod maintenance_manifest_store_coordinator_writes_tests;
mod dream_state_estate;
mod dream_state_manifest_store;
mod dreaming_state_lifecycle_rits;
#[path = "../serial/mod.rs"]
mod serial;
