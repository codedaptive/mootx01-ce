// codechi:test rit
//! A drawers subscription ends when its storage handles drop, and a dropped consumer is deregistered.

use std::sync::mpsc::RecvTimeoutError;
use std::sync::Arc;
use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::sensitivity_filtered_storage::SensitivityFilteredStorage;
use locus_kit::sensitivity_filtered_storage::SensitivityRetractionError;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::schema::SchemaDeclaration;
use persistence_kit::*;
use uuid::Uuid;

use super::support::*;

/// Rust-only: the worker holds the storage seam weakly; dropping these storage
/// handles closes its upstream. Swift's task is cancelled by `onTermination` or
/// ends on upstream completion, not storage drop.
#[test]
fn a_drawers_subscription_ends_when_every_handle_to_its_storage_is_dropped() {
    let base: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    base.open(&SchemaDeclaration::new("SensitivityOutboundLifetimeProbe", 1, six_tables())).expect("schema");
    let ceiling = SensitivityFilteredStorage::new(base.clone(), AdjectiveSensitivity::Elevated, crate::support::fixed_clock::fixed_clock());
    let output = ceiling.observer().observe("drawers", every_event()).expect("observe");
    drop(ceiling);
    drop(base);
    assert!(matches!(output.recv_timeout(WAIT), Err(RecvTimeoutError::Disconnected)),
            "the worker must not keep its upstream storage alive after its handles are dropped");
}

#[test]
fn a_dropped_drawers_consumer_is_deregistered_at_the_next_send() {
    let f = fixture(None);
    let key = Uuid::new_v4();
    store(&f.inner, "drawers", key, Some(RESTRICTED));
    let ceiling = SensitivityFilteredStorage::new(f.storage.clone(), AdjectiveSensitivity::Secret, crate::support::fixed_clock::fixed_clock());
    let _upstreams = [f.observer.feed("drawers"), f.observer.feed("drawers")];
    let first = ceiling.observer().observe("drawers", every_event()).expect("observe");
    let second = ceiling.observer().observe("drawers", every_event()).expect("observe");
    drop(first);
    assert_eq!(ceiling.retract_and_lower_ceiling(AdjectiveSensitivity::Elevated, &["drawers"]), Ok(()),
               "a dead consumer does not prevent delivery to the live one");
    assert_tombstone(&next(&second, "the live consumer"), "drawers", key, "the live consumer");
    drop(second);
    assert_eq!(ceiling.retract_and_lower_ceiling(AdjectiveSensitivity::Elevated, &["drawers"]),
               Err(SensitivityRetractionError::StreamTerminated { table: "drawers".into(), row_key: key }),
               "the next send discovers and deregisters the last dropped consumer");
}
