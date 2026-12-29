use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use genius_locus_kit::coordinator::EstateLifetime;
use genius_locus_kit::estate_catalog::{EstateCatalog, EstateCatalogError};
use moot_mgr::estate_admin::{AdminError, EstateAdmin};
use moot_mgr::manager_config::ManagerConfig;
use moot_mgr::resident_host::ResidentHost;
use moot_mgr::{HttpReadApi, MootManager, NewEstatePostureSource};

use super::support::{
    assert_no_directory_key, request, write_default_estate, Case, CatalogState, RelativeEstates, HOST_NOW,
    NOW, TOKEN,
};

#[test]
fn install_tree_refuses_sqlite_create() {
    let case = Case::new("tree-sqlite");
    let tree = case.root.join(".mootx01");
    let estates = tree.join("estates");
    EstateCatalog::set_install_tree_home_override(Some(case.root.clone()));
    let err = EstateAdmin::new(estates.to_string_lossy(), case.root.join("estates.identity"))
        .provision(&request("InstallTree", "SQLite"), NOW)
        .expect_err("SQLite create inside the install tree must be refused");
    assert_eq!(err, AdminError::InsideInstallTree {
        refusal: EstateCatalogError::InsideInstallTree { path: estates.clone(), tree: tree.clone() },
    });
    assert_eq!(err.detail(), format!(
        "refused: {} is inside {}, which uninstall removes; choose a path outside it",
        estates.display(), tree.display()
    ));
    assert!(!estates.join("db.key").exists());
    assert!(!tree.join("estates.key-backup").exists());
    assert!(!estates.exists());
    assert!(!case.root.join("estates.identity").exists());
    assert!(!tree.exists(), "no estate file or manifest is created");
}

#[test]
fn install_tree_refuses_relative_estates_directory() {
    let case = Case::new("tree-relative");
    let home = std::env::current_dir().unwrap();
    let relative = PathBuf::from(".mootx01").join(format!("estates-{}", uuid::Uuid::new_v4()));
    let estates = home.join(&relative);
    let _cleanup = RelativeEstates(estates.clone());
    EstateCatalog::set_install_tree_home_override(Some(home.clone()));
    let err = EstateAdmin::new(relative.to_string_lossy(), case.root.join("estates.identity"))
        .provision(&request("InstallTree", "SQLite"), NOW)
        .expect_err("relative SQLite directory inside the install tree must be refused");
    assert_eq!(err, AdminError::InsideInstallTree {
        refusal: EstateCatalogError::InsideInstallTree { path: estates.clone(), tree: home.join(".mootx01") },
    });
    assert!(!estates.exists());
}

#[test]
fn install_tree_skips_in_memory_create() {
    let case = Case::new("tree-memory");
    let estates = case.root.join(".mootx01").join("estates");
    EstateCatalog::set_install_tree_home_override(Some(case.root.clone()));
    let result = EstateAdmin::new(estates.to_string_lossy(), case.root.join("estates.identity"))
        .with_lifetime(EstateLifetime::Ephemeral)
        .provision(&request("InstallTree", "InMemory"), NOW)
        .expect("InMemory create must not be checked");
    assert!(result.ok);
    assert!(result.estate_uuid.is_some());
    assert!(!estates.exists());
}

#[test]
fn install_tree_allows_outside_create() {
    let case = Case::new("tree-outside");
    let estates = case.estates();
    EstateCatalog::set_install_tree_home_override(Some(case.root.join("other-home")));
    let result = case.admin(NewEstatePostureSource::Encrypted)
        .provision(&request("InstallTree", "SQLite"), NOW)
        .expect("SQLite create outside the install tree must succeed");
    assert!(result.ok);
    assert!(result.estate_uuid.is_some());
    let files = std::fs::read_dir(&estates).unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "sqlite"))
        .count();
    assert_eq!(files, 1);
}

#[test]
fn install_tree_verb_refuses_sqlite_create() {
    let case = Case::new("tree-verb");
    let tree = case.root.join(".mootx01");
    let estates = tree.join("estates");
    let manager = Arc::new(Mutex::new(MootManager::new(ManagerConfig::new(
        format!("{}/stats.sqlite", case.root.display()), 100_000, 3600,
    ))));
    let admin = Arc::new(Mutex::new(
        EstateAdmin::new(estates.to_string_lossy(), case.root.join("estates.identity"))
            .with_lifetime(EstateLifetime::Ephemeral),
    ));
    let api = HttpReadApi::new(manager, admin, 0, TOKEN.to_string(), HOST_NOW);
    EstateCatalog::set_install_tree_home_override(Some(case.root.clone()));
    let body = serde_json::to_vec(&request("InstallTree", "SQLite")).unwrap();
    let resp = api.apply_control("/api/control/estate/provision", &body);
    let json: serde_json::Value = serde_json::from_slice(&resp.json).unwrap();
    assert!(!resp.ok);
    assert_eq!(json["ok"], false);
    assert_eq!(json["detail"], format!(
        "refused: {} is inside {}, which uninstall removes; choose a path outside it",
        estates.display(), tree.display()
    ));
    assert!(!tree.exists());
}

#[test]
fn install_tree_host_start_is_not_refused() {
    let case = Case::new("tree-host");
    write_default_estate(CatalogState::Plaintext);
    EstateCatalog::set_install_tree_home_override(Some(case.root.clone()));
    let estates = case.root.join(".mootx01").join("estates");
    let mut host = ResidentHost::new(
        case.host_config_at(estates.to_string_lossy(), NewEstatePostureSource::DefaultEstate),
        HOST_NOW,
    );
    host.start().expect("a host whose estates directory is inside the install tree starts");
    host.stop();
    drop(host);
    assert_no_directory_key(&estates);
}
