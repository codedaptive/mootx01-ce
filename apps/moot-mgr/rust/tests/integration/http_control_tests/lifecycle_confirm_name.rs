//! Lifecycle bodies with a stray confirmName, and the lane status verb, through `apply_control`.

use genius_locus_kit::coordinator::EstateLifetime;
use moot_mgr::manager_config::ManagerConfig;

use super::support::{scratch_dir, NOW, TOKEN};

// ──────────── lifecycle body with a stray confirmName (ruling R-13 (MOOT_MGR_SPEC §16, Estate removal)) ─────────────
//
// moot-mgr does not remove estates (R-13 (MOOT_MGR_SPEC §16, Estate removal); see BUG-16 (docs/reference/MOOT_MGR_INTERFACE.md)),
// so no control verb takes a `confirmName`. A lifecycle body that carries one still applies
// its verb.
// The estate/destroy tests are in-module in src/estate_admin/tests/estate_destroy.rs, on the test-only hosted-row seam.

type SharedAdmin = std::sync::Arc<std::sync::Mutex<moot_mgr::EstateAdmin>>;

/// An `HttpReadApi` over a scratch manager and admin engine, with no listener
/// bound: `apply_control` is the dispatch both gated surfaces route through.
// R-326 / S-359: test estates are ephemeral, so no durable identity is written.
fn scratch_api() -> (moot_mgr::HttpReadApi, SharedAdmin) {
    use std::sync::{Arc, Mutex};
    let dir = scratch_dir();
    std::fs::create_dir_all(&dir).unwrap();
    let manager = Arc::new(Mutex::new(moot_mgr::MootManager::new(ManagerConfig::new(
        format!("{dir}/stats.sqlite"),
        100_000,
        3600,
    ))));
    let admin = Arc::new(Mutex::new(
        moot_mgr::EstateAdmin::new(
            format!("{dir}/estates"),
            format!("{dir}/estates.identity"),
        )
        .with_lifetime(EstateLifetime::Ephemeral),
    ));
    let api = moot_mgr::HttpReadApi::new(manager, Arc::clone(&admin), 0, TOKEN.to_string(), NOW);
    (api, admin)
}

/// Provision one scratch LocusOnly/InMemory estate through `apply_control`; return its UUID.
fn provision_via_apply_control(api: &moot_mgr::HttpReadApi, name: &str) -> String {
    let body = format!(
        r#"{{"estateName":"{name}","kind":"LocusOnly","backend":"InMemory","zoomWindowLow":1,"zoomWindowHigh":10,"frameworkProfile":"KnowledgeWork","syncMode":"None","owner":"gate-test"}}"#
    );
    let resp = api.apply_control("/api/control/estate/provision", body.as_bytes());
    let v: serde_json::Value = serde_json::from_slice(&resp.json).unwrap();
    assert_eq!(v["ok"], serde_json::Value::Bool(true), "provision reply: {v}");
    v["estateUUID"].as_str().unwrap().to_string()
}

/// A lifecycle-shaped body carrying a `confirmName` key, which
/// `EstateLifecycleRequest` does not model.
fn lifecycle_body_with_confirm(uuid: &str, typed_name: &str) -> String {
    format!(r#"{{"confirmName":"{typed_name}","estateUUID":"{uuid}"}}"#)
}

/// The mount state the admin engine reports for `uuid`, or None when not hosted.
fn hosted_mount_state(admin: &SharedAdmin, uuid: &str) -> Option<String> {
    admin
        .lock()
        .unwrap()
        .payload()
        .hosted
        .into_iter()
        .find(|e| e.estate_uuid == uuid)
        .map(|e| e.mount_state)
}

#[test]
fn lane_status_with_nothing_held_answers_needs_password() {
    let (api, _) = scratch_api();
    let response = api.apply_control("/api/control/lane/status", b"");
    assert!(response.ok);
    assert_eq!(response.json, br#"{"ok":true,"state":"needs_password"}"#);
}

#[test]
fn quiesce_with_stray_confirm_name_still_succeeds() {
    let (api, admin) = scratch_api();
    let uuid = provision_via_apply_control(&api, "Stray");
    let resp = api.apply_control(
        "/api/control/estate/quiesce",
        lifecycle_body_with_confirm(&uuid, "Stray").as_bytes(),
    );
    let v: serde_json::Value = serde_json::from_slice(&resp.json).unwrap();
    assert_eq!(v["ok"], serde_json::Value::Bool(true), "quiesce reply: {v}");
    assert_eq!(v["mountState"], serde_json::Value::String("quiesced".into()));
    assert_eq!(hosted_mount_state(&admin, &uuid).as_deref(), Some("quiesced"));
}
