// codechi:test zut
//! The LP-0 test entry points, one per vector file.

use super::support::run_vector_file;

// ---------------------------------------------------------------------------
// Test entry points — one per vector file
// ---------------------------------------------------------------------------

#[test]
fn lp0_drawer_lifecycle() {
    run_vector_file("drawer_lifecycle.json");
}

#[test]
fn lp0_tunnel_traverse() {
    run_vector_file("tunnel_traverse.json");
}

#[test]
fn lp0_kgfact_temporal() {
    run_vector_file("kgfact_temporal.json");
}

#[test]
fn lp0_recall_stream() {
    run_vector_file("recall_stream.json");
}
