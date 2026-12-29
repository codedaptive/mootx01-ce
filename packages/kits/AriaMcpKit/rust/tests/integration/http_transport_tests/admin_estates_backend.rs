//! GET /api/admin/estates: the hosted key, and each hosted estate labelled
//! with its own backend.

use aria_mcp::dispatcher::Dispatcher;

use crate::scratch;
use scratch::ScratchDir;

use super::support::{round_trip_get, round_trip_get_with};

#[test]
fn http_get_admin_estates_returns_200_with_hosted_key() {
    let (status, body) = round_trip_get("/api/admin/estates");
    assert_eq!(status, 200);
    let v: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert!(v.get("hosted").is_some(), "expected 'hosted' key in /api/admin/estates response");
    assert!(v["hosted"].is_array());
    // At minimum the default in-memory estate is present.
    assert!(!v["hosted"].as_array().unwrap().is_empty());
}

/// Each hosted estate reports ITS OWN backend, not the default's.
///
/// Reading `registry.backend` once would report a SQLite default and a registered
/// in-memory extra both as "SQLite", and an operator troubleshooting the extra
/// would read the wrong backend. A registry with two backends is the only
/// shape that tells the two readings apart.
#[test]
fn http_get_admin_estates_labels_each_estate_with_its_own_backend() {
    // The config override also sets GLK's process fallback, read by every
    // registry constructor on threads without an override.
    if crate::reexec::run_in_child() {
        return;
    }

    let scratch = ScratchDir::new("aria-admin-backends");
    genius_locus_kit::EstateCatalog::set_configuration_directory_override(Some(scratch.path().to_path_buf()));
    let path = scratch.join("estate.sqlite").to_string_lossy().into_owned();
    let mut registry = aria_mcp::estate_registry::EstateRegistry::new_sqlite(&path, "admin-backends-owner")
        .expect("scratch SQLite estate must open");
    let extra = registry.register_inmemory("admin-backends-extra");
    let dispatcher = Dispatcher::new(registry, "ARIA_MCP_Rust", "0.1.0", "test", None);

    let (status, body) = round_trip_get_with("/api/admin/estates", dispatcher);
    assert_eq!(status, 200);
    let v: serde_json::Value = serde_json::from_slice(&body).unwrap();
    let hosted = v["hosted"].as_array().expect("hosted array");

    let backends: Vec<&str> = hosted
        .iter()
        .filter_map(|e| e["backend"].as_str())
        .collect();
    assert!(backends.contains(&"SQLite"), "the default must report SQLite, got {backends:?}");
    assert!(
        backends.contains(&"InMemory"),
        "the registered in-memory extra must report InMemory, got {backends:?}"
    );

    let extra_row = hosted
        .iter()
        .find(|e| e["estateUUID"].as_str() == Some(&extra.to_string()))
        .expect("the extra must be listed");
    assert_eq!(extra_row["backend"].as_str(), Some("InMemory"));
}
