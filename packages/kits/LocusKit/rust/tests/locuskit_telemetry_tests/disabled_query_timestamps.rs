// codechi:test rit
//! Queries emit no timestamp samples while monitoring is off.
//!
//! §8 Timestamps
//!
//! A metric's ts is epoch seconds. The KGFact and Tunnel add metrics carry the
//! noun's own filed_at, which the store holds in epoch milliseconds, so a fact
//! filed at 1_700_000_000_500 ms must arrive as exactly 1_700_000_000.5. The
//! drawer and KGFact query metrics carry the wall clock read at emission, so
//! each ts must fall between a wall-clock read taken before the call and one
//! taken after it. Latency values keep their existing duration semantics and
//! are not asserted here.

use std::sync::Arc;

use intellectus_lib::Intellectus;
use locus_kit::drawer_store::DrawerStore;

use crate::serial::global_lock;
use super::support::{
    CapturingSink, TelemetryReset, estate_tag_of, file_drawer_in_wing, make_fresh_store,
    sample_drawer, sample_kgfact, sample_tunnel, tid,
};

/// With monitoring disabled, no query and no add emits any sample for the
/// estate, timestamped or not. Each operation has its own assertion, so a leak
/// names the operation. This test cannot observe whether the wall-clock read
/// happens, so it does not prove that the timestamp clock sits behind the gate;
/// that placement is checked by inspecting src/telemetry.rs.
#[test]
fn disabled_queries_emit_no_timestamp_samples() {
    let _guard = global_lock();
    let _reset = TelemetryReset;
    let store = make_fresh_store();
    let estate = estate_tag_of(&store);
    Intellectus::set_enabled(false);
    store.add_drawer(&sample_drawer("dq1"), 1_000_000).expect("add_drawer dq1");
    store.add_drawer(&sample_drawer("dq2"), 1_000_001).expect("add_drawer dq2");
    store.add_kg_fact(&sample_kgfact("dk1", "dq1")).expect("add_kg_fact dk1");
    file_drawer_in_wing(&store, "Disabled Wing", "Disabled Room", "dw1");

    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    // Monitoring stays disabled for every call below.
    let assert_silent = |op: &str| {
        assert_eq!(
            sink.count_for_estate_tag(&estate),
            0,
            "{op} must emit no sample when monitoring is disabled"
        );
    };

    store.drawers_in_wing("Disabled Empty").expect("drawers_in_wing (empty) must succeed");
    assert_silent("drawers_in_wing (empty wing)");
    store.drawers_in_wing("Disabled Wing").expect("drawers_in_wing (non-empty) must succeed");
    assert_silent("drawers_in_wing (non-empty wing)");
    store.all_drawers().expect("all_drawers must succeed");
    assert_silent("all_drawers");
    store.all_drawers_bounded(None).expect("all_drawers_bounded must succeed");
    assert_silent("all_drawers_bounded");
    store.all_drawers_bounded_projected(None).expect("all_drawers_bounded_projected must succeed");
    assert_silent("all_drawers_bounded_projected");
    store.all_drawers_bounded_desc(None).expect("all_drawers_bounded_desc must succeed");
    assert_silent("all_drawers_bounded_desc");
    store.all_drawers_bounded_projected_desc(None).expect("all_drawers_bounded_projected_desc must succeed");
    assert_silent("all_drawers_bounded_projected_desc");
    store.kg_facts_for_drawer(&tid("dq1")).expect("kg_facts_for_drawer must succeed");
    assert_silent("kg_facts_for_drawer");
    store.all_kg_facts().expect("all_kg_facts must succeed");
    assert_silent("all_kg_facts");
    store.all_kg_facts_including_retired().expect("all_kg_facts_including_retired must succeed");
    assert_silent("all_kg_facts_including_retired");
    store.add_kg_fact(&sample_kgfact("dk2", "dq2")).expect("add_kg_fact dk2 must succeed");
    assert_silent("add_kg_fact");
    store.add_tunnel(&sample_tunnel("dq1", "dq2")).expect("add_tunnel must succeed");
    assert_silent("add_tunnel");
}
