//! Authorization: missing, foreign, valid and renewal, and a denied vault selection.

use mootx01_cli::test_support::community::obsidian::{Scratch, ESTATE, OTHER};
use serde_json::json;
use std::fs;

use super::support::CoordinatorSteps;

#[test]
fn authorization_missing_enable_refused() {
    let f = Scratch::new();
    let c = f.coordinator();
    assert_eq!(c.enable()["structuredContent"], json!({"outcome":"refused", "reason":"vault-authorization-missing"}));
    assert_eq!(c.status()["structuredContent"], json!({"state":"blocked", "reason":"vault-authorization-missing"}));
    assert_eq!(c.authorization()["structuredContent"], json!({"state":"missing"}));
    assert!(f.sync.starts.lock().unwrap().is_empty());
}

#[test]
fn authorization_from_another_estate_is_refused() {
    let f = Scratch::new();
    f.select(&f.coordinator());
    let other = f.coordinator_for(OTHER);
    assert_eq!(other.authorization()["structuredContent"], json!({"state":"missing"}));
    assert_eq!(other.status()["structuredContent"], json!({"state":"blocked", "reason":"vault-authorization-missing"}));
    assert_eq!(other.enable()["structuredContent"], json!({"outcome":"refused", "reason":"vault-authorization-missing"}));
}

#[test]
fn authorization_valid_and_renewal_are_projected() {
    let f = Scratch::new();
    let c = f.coordinator();
    f.auth(ESTATE, &f.url(), false, None);
    assert_eq!(c.authorization()["structuredContent"], json!({"state":"valid", "vaultURL":f.url(), "displayName":"Notes"}));
    f.auth(ESTATE, &f.url(), true, Some("vault-access-revoked"));
    assert_eq!(c.authorization()["structuredContent"], json!({"state":"needsRenewal", "vaultURL":f.url(), "displayName":"Notes", "reason":"vault-access-revoked"}));
    f.auth(ESTATE, &f.url(), true, None);
    assert_eq!(c.authorization()["structuredContent"], json!({"state":"valid", "vaultURL":f.url(), "displayName":"Notes"}));
}

#[test]
fn select_vault_invalid_bookmark_denied() {
    let f = Scratch::new();
    let c = f.coordinator();
    let file = f.root.path().join("file");
    fs::write(&file, "not a directory").unwrap();
    let missing = format!("file://{}", f.root.path().join("missing").display());
    let file_url = format!("file://{}", file.display());
    for bookmark in [&[0xff][..], b"https://example.com/vault", missing.as_bytes(), file_url.as_bytes()] {
        assert_eq!(c.select_vault(bookmark, "Bad")["structuredContent"], json!({"outcome":"denied","reason":"vault-authorization-missing"}));
    }
    assert_eq!(c.authorization()["structuredContent"], json!({"state":"missing"}));
}
