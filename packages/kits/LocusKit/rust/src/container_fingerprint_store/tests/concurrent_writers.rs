// codechi:test rit
// Concurrent writers (LOCUSKIT_SPEC B-7b).

use super::*;
use super::support::two_connections;

/// Two writers OR different adjective bits into one room at once, one
/// bit per call, 31 calls each. Every bit survives in the room row and
/// in the wing roll-up: no update reads a row the other has changed and
/// writes its stale copy back.
#[test]
fn concurrent_or_in_from_two_connections_keeps_every_bit() {
    let fx = two_connections();
    std::thread::scope(|s| {
        s.spawn(|| for bit in 0..31 { fx.a.or_in("w", "r", 1 << bit, 0, 0, 1).unwrap(); });
        s.spawn(|| for bit in 31..62 { fx.b.or_in("w", "r", 1 << bit, 0, 0, 2).unwrap(); });
    });
    let all: i64 = (1i64 << 62) - 1;
    assert_eq!(fx.a.get("w", "r").unwrap().unwrap().adjective, all, "room row lost a bit");
    assert_eq!(fx.b.get("w", "").unwrap().unwrap().adjective, all, "wing roll-up lost a bit");
}

/// Two writers AND different cleared bits into one room's
/// `operational_and` at once. Every cleared bit stays cleared: a lost
/// AND would leave a bit set that no drawer carries (the unsafe
/// direction for the distillation sweep).
#[test]
fn concurrent_and_in_from_two_connections_clears_every_bit() {
    let fx = two_connections();
    fx.a.or_in("w", "r", 0, -1, 0, 1).unwrap();
    std::thread::scope(|s| {
        s.spawn(|| for bit in 0..31 { fx.a.and_in_operational("w", "r", !(1i64 << bit), 2).unwrap(); });
        s.spawn(|| for bit in 31..62 { fx.b.and_in_operational("w", "r", !(1i64 << bit), 3).unwrap(); });
    });
    let cleared: i64 = !((1i64 << 62) - 1);
    assert_eq!(fx.a.get("w", "r").unwrap().unwrap().operational_and, cleared, "room AND kept a bit");
    assert_eq!(fx.b.get("w", "").unwrap().unwrap().operational_and, cleared, "wing AND kept a bit");
}

/// The update runs in one transaction and writes through that
/// transaction's own handle, never the storage's pooled one, which on
/// PostgreSQL would be another connection outside it (PERSISTENCEKIT_SPEC
/// B-2a). `BlockHandleOnlyStorage` fails any write through the storage's
/// handle while a block is open.
#[test]
fn or_in_and_and_in_write_through_the_transaction_handle() {
    use persistence_kit::test_support::BlockHandleOnlyStorage;
    let inner = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let store = ContainerFingerprintStore::new(Arc::new(BlockHandleOnlyStorage::new(inner))).unwrap();
    store.or_in("w", "r", 0b01, 0b11, 0, 1).unwrap();
    store.or_in("w", "r", 0b10, 0b01, 0, 2).unwrap();
    store.and_in_operational("w", "r", 0b10, 3).unwrap();
    let fp = store.get("w", "r").unwrap().unwrap();
    assert_eq!((fp.adjective, fp.operational, fp.operational_and), (0b11, 0b11, 0b00));
    // AND into a container with no row writes nothing (nothing to lower).
    store.and_in_operational("w", "absent", 0, 4).unwrap();
    assert!(store.get("w", "absent").unwrap().is_none());
}
