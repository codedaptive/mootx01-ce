// codechi:test rit
//! Concurrent OR and AND fingerprint updates from two pools keep every bit.

use std::sync::Arc;
use locus_kit::container_fingerprint_store::ContainerFingerprintStore;
use persistence_kit::storage::{BackendConfiguration, EstateConfiguration};
use persistence_kit::PostgresStorage;
use uuid::Uuid;
use super::support::{url, unique};

/// Two fingerprint stores on the estate the URL names, each over its own
/// storage and pool, as two processes hold them. PostgreSQL does not read the
/// configuration's estate id, so both open the same `moot` schema.
fn two_stores(url: &str) -> (ContainerFingerprintStore, ContainerFingerprintStore) {
    let open = || {
        let storage = PostgresStorage::new(EstateConfiguration::new(
            Uuid::nil(),
            BackendConfiguration::Postgresql {
                connection_string: url.to_string(),
                pool_size: 2,
                connection_timeout_secs: 5.0,
                idle_timeout_secs: 30.0,
            },
        ))
        .expect("connect postgres");
        ContainerFingerprintStore::new(Arc::new(storage)).expect("open schema")
    };
    let a = open();
    let b = open();
    (a, b)
}

#[test]
fn live_concurrent_or_in_keeps_every_bit() {
    let Some(url) = url() else { return };
    let (a, b) = two_stores(&url);
    let (w, r) = (unique("w"), unique("r"));
    std::thread::scope(|s| {
        s.spawn(|| for bit in 0..31 { a.or_in(&w, &r, 1 << bit, 0, 0, 1).unwrap(); });
        s.spawn(|| for bit in 31..62 { b.or_in(&w, &r, 1 << bit, 0, 0, 2).unwrap(); });
    });
    let all: i64 = (1i64 << 62) - 1;
    let room = a.get(&w, &r).unwrap().unwrap().adjective;
    let wing = b.get(&w, "").unwrap().unwrap().adjective;
    eprintln!("live_concurrent_or_in_keeps_every_bit: room {room:x} wing {wing:x}");
    assert_eq!(room, all, "room row lost a bit");
    assert_eq!(wing, all, "wing roll-up lost a bit");
}

#[test]
fn live_concurrent_and_in_clears_every_bit() {
    let Some(url) = url() else { return };
    let (a, b) = two_stores(&url);
    // A fresh room: its AND aggregate starts at the -1 this first write folds in.
    let (w, r) = (unique("w"), unique("r"));
    a.or_in(&w, &r, 0, -1, 0, 1).unwrap();
    std::thread::scope(|s| {
        s.spawn(|| for bit in 0..31 { a.and_in_operational(&w, &r, !(1i64 << bit), 2).unwrap(); });
        s.spawn(|| for bit in 31..62 { b.and_in_operational(&w, &r, !(1i64 << bit), 3).unwrap(); });
    });
    let cleared: i64 = !((1i64 << 62) - 1);
    let room = a.get(&w, &r).unwrap().unwrap().operational_and;
    let wing = b.get(&w, "").unwrap().unwrap().operational_and;
    eprintln!("live_concurrent_and_in_clears_every_bit: room {room:x} wing {wing:x}");
    assert_eq!(room, cleared, "room AND kept a bit");
    assert_eq!(wing, cleared, "wing AND kept a bit");
}
