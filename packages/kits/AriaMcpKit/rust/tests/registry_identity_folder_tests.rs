// codechi:test rit
//! Rust-only custody gates: Swift's host chooses its Keychain custody in
//! apps/aria-mcp-server/Sources/aria-mcp/AriaMCPMain+Run.swift, so it has no
//! coordinator identity folder and these tests have no Swift twin.
//!
//! Both children set the catalog configuration override; every registry constructor
//! on unrelated threads reads its process fallback.

use aria_mcp::estate_registry::{EstateOpening, EstateRegistry};
use genius_locus_kit::{
    CustodyMode, EstateCatalog, GrantLifetime, GrantOptions, GrantScope, ReSharePermission,
};
use std::path::{Path, PathBuf};
use uuid::Uuid;

use crate::scratch;
use scratch::ScratchDir;

const NOW: f64 = 1_700_000_000.0;

fn scratch_files(root: &Path, folder: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for entry in std::fs::read_dir(folder).expect("scratch directory must be readable") {
        let entry = entry.expect("scratch entry must be readable");
        let kind = entry.file_type().expect("scratch entry type must be readable");
        assert!(!kind.is_symlink(), "scratch entries must not redirect outside the root");
        let path = entry.path().canonicalize().expect("scratch entry must resolve");
        assert!(path.starts_with(root), "created path must stay under scratch: {}", path.display());
        if kind.is_dir() {
            files.extend(scratch_files(root, &path));
        } else {
            assert!(kind.is_file(), "scratch entry must be a regular file");
            files.push(path);
        }
    }
    files.sort();
    files
}

fn assert_grant_uses_scratch_identity(registry: &EstateRegistry, root: &Path, config: &Path) {
    let issued = registry.coord.lock().unwrap().issue_grant(
        &registry.default.handle,
        GrantOptions {
            grantee_estate_id: Uuid::new_v4(),
            scope: GrantScope::WholeEstate,
            custody_mode: CustodyMode::Mediated,
            lifetime: GrantLifetime::Permanent,
            content_level: 0,
            re_share_permission: ReSharePermission::None,
        },
        NOW,
    ).expect("registered estate must sign a grant with its own identity");
    assert!(!issued.grant.signature.is_empty(), "grant must be signed");
    let identity = config.join(moot_product_identity::storage::IDENTITY_FOLDER);
    let filename = format!("{}.key", registry.default.estate_id);
    let key = identity.join(&filename);
    assert!(key.is_file(), "identity key must land in scratch config: {}", key.display());
    assert_eq!(std::fs::read(&key).unwrap().len(), 32, "Ed25519 seed length");

    // Product identity resolves the real platform directory independently of the catalog seam.
    let real_identity = moot_product_identity::storage::configuration_directory()
        .join(moot_product_identity::storage::IDENTITY_FOLDER);
    assert_ne!(real_identity, identity, "scratch custody must not select the real identity folder");
    assert!(
        !real_identity.join(filename).try_exists().expect("real identity key path must be inspectable"),
        "this estate's key must not exist in the real identity folder"
    );

    let root = root.canonicalize().expect("scratch root must resolve");
    let files = scratch_files(&root, &root);
    let identity = identity.canonicalize().expect("scratch identity folder must resolve");
    let identities: Vec<_> = files.into_iter().filter(|path| path.starts_with(&identity)).collect();
    assert_eq!(identities, vec![key.canonicalize().unwrap()], "only this estate's key belongs in scratch identity");
}

// slow: a real registered SQLite open and signed grant verify durable key custody (5.822 s baseline solo).
#[test]
fn sqlite_registered_registry_owns_its_identity_folder() {
    if crate::reexec::run_in_child() {
        return;
    }

    let scratch = ScratchDir::new("aria-registry-identity-sqlite");
    let config = scratch.join("config");
    std::fs::create_dir(&config).expect("scratch configuration directory must exist");
    EstateCatalog::set_configuration_directory_override(Some(config.clone()));
    let registry = EstateRegistry::new_sqlite_with(
        scratch.join("estate.sqlite").to_str().unwrap(),
        "identity-folder-owner",
        EstateOpening::REGISTERED,
        persistence_kit::EstateEncryptionConfig::plaintext(),
    ).expect("registered SQLite estate must open with identity custody");
    assert_grant_uses_scratch_identity(&registry, scratch.path(), &config);
}

#[test]
fn postgres_registered_registry_owns_its_identity_folder() {
    let Some(url) = std::env::var("PERSISTENCEKIT_PG_URL").ok().filter(|url| !url.is_empty()) else {
        eprintln!("skip: PERSISTENCEKIT_PG_URL not set — PostgreSQL identity custody needs a live server");
        return;
    };
    if crate::reexec::run_in_child() {
        return;
    }
    let scratch = ScratchDir::new("aria-registry-identity-postgres");
    let config = scratch.join("config");
    std::fs::create_dir(&config).expect("scratch configuration directory must exist");
    EstateCatalog::set_configuration_directory_override(Some(config.clone()));
    let registry = EstateRegistry::new_postgres_with(
        &url, "identity-folder-owner", EstateOpening::REGISTERED,
    ).expect("registered PostgreSQL estate must open with identity custody");
    assert_grant_uses_scratch_identity(&registry, scratch.path(), &config);
}
