// codechi:test rit
//! KGFact and tunnel add metrics carry the noun's `filed_at`.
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

use intellectus_lib::{Intellectus, StatSample};
use locus_kit::drawer_store::DrawerStore;

use crate::serial::global_lock;
use super::support::{
    TelemetryReset, estate_tag_of, install_enabled_sink, make_fresh_store, sample_drawer,
    sample_kgfact, sample_tunnel,
};

/// add_kg_fact's add_count carries the fact's own filed_at in epoch seconds.
/// filed_at 1_700_000_000_500 ms must give ts 1_700_000_000.5, so a raw
/// millisecond value and a zero placeholder both fail.
#[test]
fn kg_fact_add_uses_filed_at_timestamp() {
    let _guard = global_lock();
    let _reset = TelemetryReset;
    let store = make_fresh_store();
    let estate = estate_tag_of(&store);
    Intellectus::set_enabled(false);
    store.add_drawer(&sample_drawer("kd1"), 1_000_000).expect("add_drawer kd1");

    let sink = install_enabled_sink();
    let mut fact = sample_kgfact("f1", "kd1");
    fact.filed_at = 1_700_000_000_500;
    store.add_kg_fact(&fact).expect("add_kg_fact must succeed");

    let samples = sink.samples_for_estate("locuskit.kgfact.add_count", &estate);
    match samples.as_slice() {
        [StatSample::Metric { ts, .. }] => assert_eq!(
            *ts, 1_700_000_000.5,
            "kgfact.add_count ts must be the fact's filed_at in epoch seconds; got {ts}"
        ),
        other => panic!("expected exactly one kgfact.add_count for estate {estate}; got {other:?}"),
    }
}

/// add_tunnel's add_count carries the tunnel's own filed_at in epoch seconds.
/// filed_at 1_700_000_000_500 ms must give ts 1_700_000_000.5. stamped_tunnel
/// rewrites only the adjective bitmap, so the stored filed_at is the caller's.
#[test]
fn tunnel_add_uses_filed_at_timestamp() {
    let _guard = global_lock();
    let _reset = TelemetryReset;
    let store = make_fresh_store();
    let estate = estate_tag_of(&store);
    Intellectus::set_enabled(false);
    store.add_drawer(&sample_drawer("t1"), 1_000_000).expect("add_drawer t1");
    store.add_drawer(&sample_drawer("t2"), 1_000_001).expect("add_drawer t2");

    let sink = install_enabled_sink();
    let mut tunnel = sample_tunnel("t1", "t2");
    tunnel.filed_at = 1_700_000_000_500;
    store.add_tunnel(&tunnel).expect("add_tunnel must succeed");

    let samples = sink.samples_for_estate("locuskit.tunnel.add_count", &estate);
    match samples.as_slice() {
        [StatSample::Metric { ts, .. }] => assert_eq!(
            *ts, 1_700_000_000.5,
            "tunnel.add_count ts must be the tunnel's filed_at in epoch seconds; got {ts}"
        ),
        other => panic!("expected exactly one tunnel.add_count for estate {estate}; got {other:?}"),
    }
}
