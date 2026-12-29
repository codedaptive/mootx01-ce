// codechi:test zut
//! `encryption_pending` gives the base's answer.

use std::sync::Arc;
use persistence_kit::*;
use super::support::{wrappers, recording};

/// Each wrapper answers `encryption_pending` with the base's answer. A wrapper
/// that leaves the trait default in place answers `false` whatever the base
/// says, which would hide an estate waiting on `mootx01 upgrade`.
fn assert_forwards_encryption_pending(base_pending: bool) {
    for name in ["InboundSyncStorage", "SensitivityFilteredStorage"] {
        let base = recording(base_pending, None);
        let as_storage: Arc<dyn Storage> = base.clone();
        let (_, wrapper) = wrappers(&as_storage).into_iter().find(|(n, _)| *n == name).unwrap();
        assert_eq!(wrapper.encryption_pending(), base_pending, "{name}: the wrapper reports the base's encryption_pending");
    }
}

/// Vector 1: a base whose encryption is pending makes both wrappers report pending.
#[test]
fn encryption_pending_is_forwarded_when_the_base_is_pending() {
    assert_forwards_encryption_pending(true);
}

/// Vector 2: a base whose encryption is not pending makes both wrappers report not pending.
#[test]
fn encryption_pending_is_forwarded_when_the_base_is_not_pending() {
    assert_forwards_encryption_pending(false);
}
