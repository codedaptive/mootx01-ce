// codechi:test rit
//! `add_tunnel` emits `tunnel.add_count`.
//!
//! §5 Tunnel emissions

use std::sync::Arc;

use intellectus_lib::Intellectus;
use locus_kit::drawer_store::DrawerStore;

use crate::serial::global_lock;
use super::support::{
    CapturingSink, TelemetryReset, estate_tag_of, make_fresh_store, sample_drawer, sample_tunnel,
};

/// add_tunnel emits tunnel.add_count when enabled.
#[test]
fn add_tunnel_emits_add_count_when_enabled() {
    let _guard = global_lock();
    let _reset = TelemetryReset;
    let store = make_fresh_store();
    let estate = estate_tag_of(&store);
    Intellectus::set_enabled(false);
    store.add_drawer(&sample_drawer("t1"), 1_000_000).expect("add_drawer t1");
    store.add_drawer(&sample_drawer("t2"), 1_000_001).expect("add_drawer t2");

    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);

    store.add_tunnel(&sample_tunnel("t1", "t2"))
        .expect("add_tunnel must succeed");

    let add_count = sink.count_for_estate("locuskit.tunnel.add_count", &estate);
    assert_eq!(add_count, 1,
        "add_tunnel must emit 1 tunnel.add_count for estate {}; got {}", estate, add_count);
}

/// Two add_tunnel calls emit two tunnel.add_count metrics.
#[test]
fn two_add_tunnel_calls_emit_two_add_count_metrics() {
    let _guard = global_lock();
    let _reset = TelemetryReset;
    let store = make_fresh_store();
    let estate = estate_tag_of(&store);
    Intellectus::set_enabled(false);
    store.add_drawer(&sample_drawer("u1"), 1_000_000).expect("add_drawer u1");
    store.add_drawer(&sample_drawer("u2"), 1_000_001).expect("add_drawer u2");
    store.add_drawer(&sample_drawer("u3"), 1_000_002).expect("add_drawer u3");

    let sink = Arc::new(CapturingSink::new());
    Intellectus::install(sink.clone());
    Intellectus::set_enabled(true);

    store.add_tunnel(&sample_tunnel("u1", "u2")).expect("add_tunnel 1");
    store.add_tunnel(&sample_tunnel("u2", "u3")).expect("add_tunnel 2");

    let tunnel_count = sink.count_for_estate("locuskit.tunnel.add_count", &estate);
    assert_eq!(tunnel_count, 2,
        "two add_tunnel calls must emit 2 tunnel.add_count for estate {}; got {}", estate, tunnel_count);
}
