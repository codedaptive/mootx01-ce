// codechi:test rit
//! `moot_estate_status` `sync_state` through the dispatcher: local-only with no
//! engine, never "connected", NoSyncEngine idle and enabled, and the key name.

use std::sync::Arc;

use aria_mcp::estate_registry::EstateRegistry;
use convergence_kit::engine::SyncEngine;
use convergence_kit::{NoSyncEngine, SyncManifest};
use persistence_kit::inmemory::InMemoryStorage;
use uuid::Uuid;

use crate::test_support::SelectedV2Session;

use super::support::{empty_args, is_success, status_data};

// ---------------------------------------------------------------------------
// Test 1: no sync engine → "sync: local-only"
// ---------------------------------------------------------------------------

/// An estate with no sync engine registered must report "sync: local-only".
#[test]
fn no_sync_engine_reports_local_only() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());
    let result = session.call("moot_estate_status", &empty_args())
        .expect("estate_status must not throw");
    assert!(is_success(&result), "estate_status must succeed; got: {result:?}");
    assert!(
        status_data(&result)["sync_state"] == "local-only",
        "Expected local-only sync_state when no engine is registered; got: {result:?}"
    );
}

// ---------------------------------------------------------------------------
// Test 2: no sync engine → never "connected"
// ---------------------------------------------------------------------------

/// With no sync engine, estate_status never reports a "connected" sync_state.
#[test]
fn fabricated_connected_literal_is_absent() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());
    let result = session.call("moot_estate_status", &empty_args())
        .expect("estate_status must not throw");
    assert!(
        status_data(&result)["sync_state"] != "connected",
        "Fabricated connected sync_state must not appear in estate_status; got: {result:?}"
    );
}

// ---------------------------------------------------------------------------
// Test 3: NoSyncEngine disabled → "sync: none (idle)"
// ---------------------------------------------------------------------------

/// An estate with a NoSyncEngine that has not been enabled must report
/// "sync: none (idle)".
#[test]
fn no_sync_engine_disabled_reports_none_idle() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());
    // Register a disabled NoSyncEngine against the default estate handle.
    {
        let handle = session.default.handle;
        let mut coord = session.coord.lock().unwrap();
        coord
            .register_sync_engine(&handle, Box::new(NoSyncEngine::new()), "none")
            .expect("register_sync_engine must succeed for an open estate");
    }

    let result = session.call("moot_estate_status", &empty_args())
        .expect("estate_status must not throw");
    assert!(is_success(&result), "estate_status must succeed; got: {result:?}");
    assert!(
        status_data(&result)["sync_state"] == "none (idle)",
        "Expected none (idle) sync_state for disabled NoSyncEngine; got: {result:?}"
    );
}

// ---------------------------------------------------------------------------
// Test 4: NoSyncEngine enabled → "sync: none (enabled, zone: …)"
// ---------------------------------------------------------------------------

/// An estate with a NoSyncEngine that has been enabled must report
/// "sync: none (enabled, zone: <zone>)".
#[test]
fn no_sync_engine_enabled_reports_none_enabled() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());

    // Build a NoSyncEngine and enable it with a test manifest.
    let mut engine = NoSyncEngine::new();
    let manifest = SyncManifest::new("test-kit", 1, "test.zone.op1", vec![]);
    let engine_storage: Arc<dyn persistence_kit::Storage> =
        Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    engine.enable(manifest, engine_storage).expect("NoSyncEngine enable must succeed");

    // Register the enabled engine against the default estate handle.
    {
        let handle = session.default.handle;
        let mut coord = session.coord.lock().unwrap();
        coord
            .register_sync_engine(&handle, Box::new(engine), "none")
            .expect("register_sync_engine must succeed for an open estate");
    }

    let result = session.call("moot_estate_status", &empty_args())
        .expect("estate_status must not throw");
    assert!(is_success(&result), "estate_status must succeed; got: {result:?}");
    assert!(
        status_data(&result)["sync_state"] == "none (enabled, zone: test.zone.op1)",
        "Expected enabled NoSyncEngine sync_state; got: {result:?}"
    );
}

// ---------------------------------------------------------------------------
// Test 5: sync field always present (correct key, not "status:")
// ---------------------------------------------------------------------------

/// The `sync_state` field is always present in the estate_status data, and
/// no `status` key is.
#[test]
fn sync_field_key_is_sync_not_status() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory());
    let result = session.call("moot_estate_status", &empty_args())
        .expect("estate_status must not throw");
    assert!(
        status_data(&result).get("sync_state").and_then(serde_json::Value::as_str).is_some(),
        "estate_status must contain sync_state; got: {result:?}"
    );
    assert!(
        status_data(&result).get("status").is_none(),
        "estate_status must not expose retired status key; got: {result:?}"
    );
}
