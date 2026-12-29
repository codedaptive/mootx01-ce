// codechi:test zit
//! `observe` and `observe_blobs` subscriptions are live when they return (K-258).

use persistence_kit::{BlobEvent, StorageEvent};
use uuid::Uuid;

use super::delivery_support::{SUBSCRIBE_ROUNDS, next_change};
use super::support::{BACKENDS, fixture, insert, observe};

// ─── Subscribe before return (K-258) ────────────────────────────────────────
//
// `observe` and `observe_blobs` return only once their subscription is live: a
// write made right after the call reaches that subscriber, and a write
// committed before the call does not. The Swift port's SQLite observer
// subscribed after `observe` returned (K-258); these are the Rust twins of its
// public-path tests. Rust registers the subscriber before returning and emits
// inline, so the row tests pass from the start. The blob tests run on both
// backends and pin SQLite blob observation as well.

/// K-258 / PERSISTENCEKIT_SPEC B-11. Swift twin: `observeDeliversChangeWrittenRightAfterSubscribing`.
///
/// A write made immediately after `observe` returns is the first change the
/// new subscriber receives.
#[test]
fn observe_delivers_change_written_right_after_subscribing() {
    for backend in BACKENDS {
        let fx = fixture(backend);
        for round in 0..SUBSCRIBE_ROUNDS {
            let rx = observe(&fx.storage);
            let id = Uuid::new_v4();
            insert(fx.storage.as_ref(), id).unwrap();
            let change = next_change(&rx, backend);
            assert_eq!(
                change.row_key,
                Some(id),
                "{backend:?} round {round}: first change is not the write made after subscribing"
            );
            assert_eq!(change.event, StorageEvent::Insert, "{backend:?} round {round}");
        }
    }
}

/// K-258 / PERSISTENCEKIT_SPEC B-11. Swift twin: `observeOmitsChangeCommittedBeforeSubscribing`.
///
/// A write committed before `observe` is not replayed to the new subscriber:
/// its first change is the write made after subscribing.
#[test]
fn observe_omits_change_committed_before_subscribing() {
    for backend in BACKENDS {
        let fx = fixture(backend);
        for round in 0..SUBSCRIBE_ROUNDS {
            let before = Uuid::new_v4();
            insert(fx.storage.as_ref(), before).unwrap();
            let rx = observe(&fx.storage);
            let after = Uuid::new_v4();
            insert(fx.storage.as_ref(), after).unwrap();
            let change = next_change(&rx, backend);
            assert_eq!(
                change.row_key,
                Some(after),
                "{backend:?} round {round}: first change is the write committed before observe (or missing)"
            );
        }
    }
}

/// K-258 / PERSISTENCEKIT_SPEC B-11. Swift twin: `observeBlobsDeliversBlobWrittenRightAfterSubscribing`.
///
/// A blob put made immediately after `observe_blobs` returns is the first blob
/// change the new subscriber receives. Both backends: a blob put outside a
/// transaction is delivered at once on SQLite, as on InMemory.
#[test]
fn observe_blobs_delivers_blob_written_right_after_subscribing() {
    for backend in BACKENDS {
        let fx = fixture(backend);
        for round in 0..SUBSCRIBE_ROUNDS {
            let rx = fx.storage.observer().observe_blobs();
            let key = format!("blob-{}", Uuid::new_v4().simple());
            fx.storage
                .blob_store()
                .put(&key, b"payload")
                .unwrap_or_else(|e| panic!("{backend:?} round {round}: blob put failed: {e:?}"));
            let change = next_change(&rx, backend);
            assert_eq!(
                change.key, key,
                "{backend:?} round {round}: first blob change is not the put made after subscribing"
            );
            assert_eq!(change.event, BlobEvent::Put, "{backend:?} round {round}");
        }
    }
}

/// K-258 / PERSISTENCEKIT_SPEC B-11. Model: `observe_omits_change_committed_before_subscribing`,
/// on the blob side, over both backends.
///
/// A blob put committed before `observe_blobs` is not replayed to the new
/// subscriber: the only blob change it receives is the put made after
/// subscribing.
#[test]
fn observe_blobs_omits_blob_committed_before_subscribing() {
    for backend in BACKENDS {
        let fx = fixture(backend);
        for round in 0..SUBSCRIBE_ROUNDS {
            let before = format!("blob-before-{}", Uuid::new_v4().simple());
            fx.storage
                .blob_store()
                .put(&before, b"payload")
                .unwrap_or_else(|e| panic!("{backend:?} round {round}: blob put failed: {e:?}"));
            let rx = fx.storage.observer().observe_blobs();
            let after = format!("blob-after-{}", Uuid::new_v4().simple());
            fx.storage
                .blob_store()
                .put(&after, b"payload")
                .unwrap_or_else(|e| panic!("{backend:?} round {round}: blob put failed: {e:?}"));
            let mut keys = vec![next_change(&rx, backend).key];
            keys.extend(rx.try_iter().map(|c| c.key));
            assert_eq!(
                keys,
                vec![after],
                "{backend:?} round {round}: blob changes must be exactly the put made after subscribing"
            );
        }
    }
}
