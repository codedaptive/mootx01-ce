// Test file: over 150 lines, under the 300-line limit for test files (small-files rule 4).
// estate_admin_tests.rs (integration group) — admin-plane tests that provision an estate:
// provision-time corpus registration, identity custody on a durable SQLite provision, the
// quiesce and drain lifecycle, and the wire spelling of a provisioned estate's UUID.
//
// All tests run against SCRATCH estates (in-memory / a temp directory). The real
// estate and ~/.mempalace are never touched. The request validation and the lifecycle
// refusal, which are refused before any estate or file is made, are in
// tests/estate_admin_tests.rs.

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

// ───────────────────────────── identity custody ─────────────────────────────

struct ScratchFolders(Vec<std::path::PathBuf>);

impl Drop for ScratchFolders {
    fn drop(&mut self) {
        for folder in &self.0 {
            let _ = std::fs::remove_dir_all(folder);
        }
    }
}

#[test]
fn durable_sqlite_provision_writes_identity_key_only_in_explicit_sibling_folder() {
    let estates_dir = scratch_estates_dir();
    let identity_folder = std::path::PathBuf::from(format!("{estates_dir}.identity"));
    // S-349: keep this test durable; the guard attempts cleanup on return or unwind.
    let _scratch = ScratchFolders(vec![
        std::path::PathBuf::from(&estates_dir),
        identity_folder.clone(),
        std::path::PathBuf::from(format!("{estates_dir}.key-backup")),
    ]);
    let mut admin = EstateAdmin::new(estates_dir.clone(), identity_folder.clone());

    let result = admin
        .provision(&req("IdentityScratch", "LocusOnly", "SQLite", "identity-tests"), NOW)
        .expect("durable SQLite provision must succeed");
    assert!(result.ok);
    let estate_id = result.estate_uuid.expect("provision returns a uuid");
    let u = uuid::Uuid::parse_str(&estate_id).expect("provision returns a valid uuid");
    // The key store names files from the typed Uuid's lowercase Display, not the wire spelling.
    let key_path = identity_folder.join(format!("{u}.key"));
    assert!(key_path.is_file(), "missing identity key: {}", key_path.display());

    let mut directories = vec![std::path::PathBuf::from(&estates_dir)];
    while let Some(directory) = directories.pop() {
        for entry in std::fs::read_dir(directory).expect("read scratch estates directory") {
            let path = entry.expect("read scratch estate entry").path();
            // `db.key` is the estates directory's install key, which an encrypted create
            // makes there on purpose (S-209); it is not an estate identity key.
            if path.file_name().and_then(|name| name.to_str()) == Some("db.key") {
                continue;
            }
            assert_ne!(
                path.extension().and_then(|extension| extension.to_str()),
                Some("key"),
                "identity key must not be stored under estates directory: {}",
                path.display(),
            );
            if path.is_dir() {
                directories.push(path);
            }
        }
    }

    drop(admin);
}

// ──────────────────── provision-with-corpus ───────────────────

#[test]
fn provisioned_estate_registers_corpus() {
    // Structural proof: the admin path provisions WITH a corpus (the coordinator
    // registers it).
    let estates_dir = scratch_estates_dir();
    let mut admin = ephemeral_admin(&estates_dir);
    let result = admin
        .provision(&req("CorpusScratch", "GLK", "InMemory", "corpus-tests"), NOW)
        .expect("provision must succeed");
    let uuid = result.estate_uuid.expect("provision returns a uuid");
    assert_eq!(admin.backing_estate_has_corpus(&uuid), Some(true));
}

// ───────────────────────── admin lifecycle ─────────────────────

#[test]
fn quiesce_then_drain_transitions_mount_state() {
    let estates_dir = scratch_estates_dir();
    let mut admin = ephemeral_admin(&estates_dir);
    let uuid = admin
        .provision(&req("LifeScratch", "LocusOnly", "InMemory", "life"), NOW)
        .unwrap()
        .estate_uuid
        .unwrap();
    let life = |u: &str| EstateLifecycleRequest {
        estate_uuid: u.to_string(),
    };
    let q = admin.quiesce(&life(&uuid)).unwrap();
    assert_eq!(q.mount_state.as_deref(), Some("quiesced"));
    let d = admin.drain(&life(&uuid)).unwrap();
    assert_eq!(d.mount_state.as_deref(), Some("quiesced"));
}

#[test]
fn provision_wire_estate_uuid_is_uppercase_hyphenated() {
    let estates_dir = scratch_estates_dir();
    let mut admin = ephemeral_admin(&estates_dir);
    let uuid = admin
        .provision(&req("WireUUID", "LocusOnly", "InMemory", "o"), NOW)
        .unwrap()
        .estate_uuid
        .unwrap();
    let payload = admin.payload();
    let json = serde_json::to_string(&payload).unwrap();
    let wire: serde_json::Value = serde_json::from_str(&json).unwrap();
    let wire_uuid = wire["hosted"][0]["estateUUID"].as_str().unwrap();
    assert_eq!(wire_uuid, uuid);
    assert_eq!(wire_uuid.len(), 36);
    assert_eq!(wire_uuid.split('-').map(str::len).collect::<Vec<_>>(), [8, 4, 4, 4, 12]);
    assert!(wire_uuid.bytes().filter(|b| *b != b'-').all(|b| b.is_ascii_hexdigit()));
    // Provision generates a random UUID; require a hex letter so case cannot pass vacuously.
    assert!(wire_uuid.bytes().any(|b| matches!(b.to_ascii_uppercase(), b'A'..=b'F')));
    assert_eq!(wire_uuid, wire_uuid.to_ascii_uppercase());
    assert!(admin.quiesce(&EstateLifecycleRequest { estate_uuid: uuid.clone() }).unwrap().ok);
    assert!(matches!(
        admin.quiesce(&EstateLifecycleRequest { estate_uuid: uuid.to_ascii_lowercase() }),
        Err(AdminError::UnknownEstate { .. })
    ));
}
