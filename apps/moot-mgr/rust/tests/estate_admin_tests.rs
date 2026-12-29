// codechi:test rit
// estate_admin_tests.rs (unit group) — admin-plane tests that make no estate and no file:
// the resolved cache default, request validation, and the lifecycle refusal for an unknown
// estate. Each provision here is refused before any storage is built, and the scratch
// directory path is only named, never created.
//
// The tests that provision an estate (corpus registration, identity custody, the quiesce
// and drain lifecycle, the wire UUID) are in tests/integration/estate_admin_tests.rs.

use genius_locus_kit::coordinator::EstateLifetime;
use moot_mgr::admin_payloads::EstateAdminRequest;
use moot_mgr::estate_admin::{AdminError, EstateAdmin};
use moot_mgr::admin_payloads::EstateLifecycleRequest;

/// A fresh, unique scratch directory path for SQLite-backed admin estates.
fn scratch_estates_dir() -> String {
    let dir = std::env::temp_dir().join(format!("moot-mgr-rs-{}", uuid::Uuid::new_v4()));
    dir.to_string_lossy().into_owned()
}

// R-326 / S-359: test estates are ephemeral, so no durable identity is written.
fn ephemeral_admin(estates_dir: &str) -> EstateAdmin {
    EstateAdmin::new(estates_dir, format!("{estates_dir}.identity"))
        .with_lifetime(EstateLifetime::Ephemeral)
}

/// A provision request the tests vary from.
fn req(name: &str, kind: &str, backend: &str, owner: &str) -> EstateAdminRequest {
    EstateAdminRequest {
        estate_name: name.to_string(),
        kind: kind.to_string(),
        backend: backend.to_string(),
        zoom_window_low: 1,
        zoom_window_high: 10,
        framework_profile: "KnowledgeWork".to_string(),
        sync_mode: "None".to_string(),
        owner: owner.to_string(),
    }
}

const NOW: i64 = 1_700_000_000;

// ───────────────────────────── cache-on ─────────────────────────────

// The cache-on and cache-off tests are in-module in src/estate_admin/tests/caching.rs, on make_storage with no estate.

#[test]
fn resolve_cache_config_default_is_enabled() {
    // In a normal test process MOOTX01_ESTATE_CACHE is unset → cache ON. (If a CI
    // runner sets it to 0 the assertion below would flip; the resident host ships
    // with it unset, which is the contract we encode.)
    if std::env::var("MOOTX01_ESTATE_CACHE").is_err() {
        let cfg = EstateAdmin::resolve_cache_config();
        assert!(cfg.enabled);
        assert!(cfg.ceiling_bytes > 0);
        // Secret-exclusion clamp holds: threshold never exceeds 2.
        assert!(cfg.sensitivity_threshold <= 2);
    }
}

// ───────────────────────── admin lifecycle + validation ─────────────────────

#[test]
fn provision_rejects_empty_name() {
    let estates_dir = scratch_estates_dir();
    let mut admin = ephemeral_admin(&estates_dir);
    let err = admin
        .provision(&req("", "GLK", "InMemory", "x"), NOW)
        .unwrap_err();
    assert!(matches!(err, AdminError::InvalidRequest { .. }));
}

mod contract_coverage {
    use super::*;

    /// Provision rejects an empty owner (MOOT_MGR_SPEC:1314-1317).
    #[test]
    fn provision_rejects_empty_owner() {
        let mut admin = ephemeral_admin(&scratch_estates_dir());
        let error = admin.provision(&req("n", "LocusOnly", "InMemory", ""), NOW).unwrap_err();
        assert!(matches!(error, AdminError::InvalidRequest { detail } if detail == "owner must not be empty"));
    }

    /// Provision rejects an unknown sync mode (MOOT_MGR_SPEC:1314-1317).
    #[test]
    fn provision_rejects_unknown_sync_mode() {
        let mut admin = ephemeral_admin(&scratch_estates_dir());
        let mut request = req("n", "LocusOnly", "InMemory", "owner");
        request.sync_mode = "Nope".into();
        let error = admin.provision(&request, NOW).unwrap_err();
        assert!(matches!(error, AdminError::InvalidRequest { detail } if detail == "unknown syncMode 'Nope'"));
    }
}

#[test]
fn provision_rejects_unknown_kind_and_backend() {
    let estates_dir = scratch_estates_dir();
    let mut admin = ephemeral_admin(&estates_dir);
    assert!(matches!(
        admin
            .provision(&req("n", "Nope", "InMemory", "x"), NOW)
            .unwrap_err(),
        AdminError::InvalidRequest { .. }
    ));
    assert!(matches!(
        admin
            .provision(&req("n", "GLK", "Nope", "x"), NOW)
            .unwrap_err(),
        AdminError::InvalidRequest { .. }
    ));
}

#[test]
fn provision_rejects_inverted_zoom_window() {
    let estates_dir = scratch_estates_dir();
    let mut admin = ephemeral_admin(&estates_dir);
    let mut r = req("n", "GLK", "InMemory", "x");
    r.zoom_window_low = 50;
    r.zoom_window_high = 10;
    assert!(matches!(
        admin.provision(&r, NOW).unwrap_err(),
        AdminError::InvalidRequest { .. }
    ));
}

#[test]
fn unknown_estate_lifecycle_errors() {
    let estates_dir = scratch_estates_dir();
    let mut admin = EstateAdmin::new(estates_dir.clone(), format!("{estates_dir}.identity"));
    let life = EstateLifecycleRequest {
        estate_uuid: uuid::Uuid::new_v4().to_string(),
    };
    assert!(matches!(
        admin.quiesce(&life).unwrap_err(),
        AdminError::UnknownEstate { .. }
    ));
}

// The hosted-payload ordering test is in-module in src/estate_admin/tests/payload.rs, on the test-only hosted-row seam.
