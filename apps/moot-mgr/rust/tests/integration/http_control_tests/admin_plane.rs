//! The gated UDS admin plane: provision visibility, corpus registration, and manifest clock.

use std::path::Path;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use genius_locus_kit::coordinator::EstateLifetime;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use persistence_kit::{BackendConfiguration, EstateConfiguration, EstateEncryptionConfig};
use moot_mgr::manager_config::ManagerConfig;
use moot_mgr::resident_host::{ResidentHost, ResidentHostConfig};
use moot_mgr::EstateAdmin;

use super::support::{get, scratch_dir, uds_control, NOW, TOKEN};
use crate::common;

// R-326 / S-359: test estates are ephemeral, so no durable identity is written.
fn make_admin_ephemeral(admin: &Mutex<EstateAdmin>, scratch: &Path) {
    let mut admin = admin.lock().unwrap();
    let placeholder = EstateAdmin::new(
        scratch.join("unused-estates").to_string_lossy().into_owned(),
        scratch.join("unused-identity"),
    );
    let taken = std::mem::replace(&mut *admin, placeholder);
    *admin = taken.with_lifetime(EstateLifetime::Ephemeral);
}

// ───────────────────── admin plane gate (provision over UDS) ────────────────

#[test]
fn admin_provision_over_uds_lights_corpus_and_appears_in_estates() {
    let dir = scratch_dir();
    std::fs::create_dir_all(&dir).unwrap();
    let socket = common::control_socket_path("hc");
    let mut cfg = ResidentHostConfig::new(
        ManagerConfig::new(format!("{dir}/stats.sqlite"), 100_000, 3600),
        0,
        TOKEN,
        socket.clone(),
        format!("{dir}/estates"),
    );
    // The daemon base is a closed port, so the estates route shows only local rows.
    cfg.daemon_base = Some(common::closed_loopback_daemon_base());
    common::seed_install_key(&cfg);
    let mut host = ResidentHost::new(cfg, NOW);
    make_admin_ephemeral(&host.admin_handle(), Path::new(&dir));
    host.start().unwrap();
    let port = host.bound_http_port();

    // Provision a GLK/InMemory estate over the gated UDS (admin plane).
    let body = r#"{"estateName":"GatedScratch","kind":"GLK","backend":"InMemory","zoomWindowLow":1,"zoomWindowHigh":10,"frameworkProfile":"KnowledgeWork","syncMode":"None","owner":"gate-test"}"#;
    let reply = uds_control(&socket, &format!("/api/control/estate/provision\t{body}"));
    assert!(reply.contains("\"ok\":true"), "provision reply: {reply}");
    assert!(reply.contains("provisioned GLK estate"));

    // The provisioned estate appears in the read-plane /api/estates admin
    // section (host-provisioned, mounted).
    let (status, estates_body) = get(port, "/api/estates");
    assert!(status.contains("200"));
    assert!(estates_body.contains("GatedScratch"), "estates: {estates_body}");
    assert!(estates_body.contains("\"mountState\":\"mounted\""));

    // The gated path holds the same guarantees: the provisioned estate is cache-on
    // and corpus-registered (the host's admin engine constructed it via provision).
    {
        let admin = host.admin_handle();
        let admin = admin.lock().unwrap();
        let hosted = admin.payload();
        let uuid = &hosted.hosted[0].estate_uuid;
        // cache-on default unless a CI runner forced it off.
        if std::env::var("MOOTX01_ESTATE_CACHE").is_err() {
            assert_eq!(admin.backing_storage_is_caching(uuid), Some(true));
        }
        assert_eq!(admin.backing_estate_has_corpus(uuid), Some(true));
    }

    host.stop();
}

/// Twin: Tests/Integration/MootManagerIntegrationTests/AdminPlaneProvisionClockTests.swift.
/// Rust's HTTP read API has no clock seam, so the route's stamp is bounded by wall clock.
#[test]
fn admin_provision_over_uds_stamps_whole_second_manifest_from_route_clock() {
    let dir = scratch_dir();
    std::fs::create_dir_all(&dir).unwrap();
    let socket = common::control_socket_path("hc");
    let estates = Path::new(&dir).join("estates");
    let mut cfg = ResidentHostConfig::new(
        ManagerConfig::new(format!("{dir}/stats.sqlite"), 100_000, 3600),
        0,
        TOKEN,
        socket.clone(),
        estates.to_string_lossy(),
    );
    cfg.daemon_base = Some(common::closed_loopback_daemon_base());
    common::seed_install_key(&cfg);
    let mut host = ResidentHost::new(cfg, NOW);
    make_admin_ephemeral(&host.admin_handle(), Path::new(&dir));
    host.start().unwrap();

    let t0 = i64::try_from(SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()).unwrap();
    let body = r#"{"estateName":"ClockScratch","kind":"LocusOnly","backend":"SQLite","zoomWindowLow":1,"zoomWindowHigh":10,"frameworkProfile":"KnowledgeWork","syncMode":"None","owner":"clock-test"}"#;
    let reply = uds_control(&socket, &format!("/api/control/estate/provision\t{body}"));
    assert!(reply.contains("\"ok\":true"), "provision reply: {reply}");
    let t1 = i64::try_from(SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()).unwrap();
    host.stop();

    // The minted storage id names the file, not the estate UUID in the reply.
    let path = std::fs::read_dir(&estates).unwrap()
        .map(|entry| entry.unwrap().path())
        .find(|path| path.extension().is_some_and(|ext| ext == "sqlite")
            && path.file_stem().and_then(|stem| stem.to_str())
                .is_some_and(|stem| uuid::Uuid::parse_str(stem).is_ok()))
        .expect("provisioned estate file");
    let file_id = uuid::Uuid::parse_str(path.file_stem().unwrap().to_str().unwrap()).unwrap();
    let mut config = EstateConfiguration::new(file_id, BackendConfiguration::Sqlite {
        path: path.to_string_lossy().into_owned(),
        busy_timeout_secs: 5.0,
    });
    let key = std::fs::read(persistence_kit::install_key_path(&estates)).unwrap();
    config.encryption_config = EstateEncryptionConfig::full_database_with_key(key);
    let store = SqliteDrawerStore::from_path_with_config(config, 42, None).unwrap();
    let manifest = store.read_manifest().unwrap();
    assert_eq!(manifest.created_at, manifest.last_modified);
    assert_eq!(manifest.created_at % 1000, 0);
    assert!(
        (t0 / 1000) * 1000 <= manifest.created_at && manifest.created_at <= t1,
        "t0={t0}, created_at={}, t1={t1}", manifest.created_at
    );
}
