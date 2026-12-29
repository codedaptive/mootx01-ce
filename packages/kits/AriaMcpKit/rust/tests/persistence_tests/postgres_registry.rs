//! `EstateRegistry::new_postgres` and `register_postgres` against a live server.

use std::collections::BTreeMap;

use aria_mcp::estate_registry::EstateRegistry;
use serving_lib::JsonValue;

use crate::scratch::ScratchDir;

// ---------------------------------------------------------------------------
// PostgreSQL estate registry tests (gated on PERSISTENCEKIT_PG_URL)
//
// DrawerStoreCore::new initialises the estate manifest on first open, which
// requires a live database connection. Both PostgreSQL registry tests are
// therefore `#[ignore]`d: a default run reports them ignored, never passed.
//
// To run them, start this checkout's scratch server (`make pg-up`), whose URL
// later make runs export, then:
//   make test-one DIR=packages/kits/AriaMcpKit/rust CARGO_TEST_ARGS="--test main persistence_tests:: -- --ignored"
// ---------------------------------------------------------------------------

/// The scratch server URL. An ignored test runs only when asked for, so a
/// missing or empty PERSISTENCEKIT_PG_URL fails it.
fn pg_url() -> String {
    std::env::var("PERSISTENCEKIT_PG_URL").ok().filter(|url| !url.is_empty())
        .expect("PERSISTENCEKIT_PG_URL must name a live PostgreSQL server (make pg-up) for this ignored live test")
}

/// `new_postgres` opens a PostgreSQL estate. Requires a live PG server because
/// DrawerStoreCore::new initialises the estate manifest on first open.
#[test]
#[ignore = "live: requires a PostgreSQL server at PERSISTENCEKIT_PG_URL; run with -- --ignored under make pg-up"]
fn new_postgres_opens_estate_with_live_server() {
    let url = pg_url();
    if crate::reexec::run_in_child() {
        return;
    }

    let scratch = ScratchDir::new("aria_mcp_persist_postgres");
    genius_locus_kit::EstateCatalog::set_configuration_directory_override(Some(scratch.path().to_path_buf()));
    let result = EstateRegistry::new_postgres(&url, "test-owner");
    assert!(
        result.is_ok(),
        "new_postgres must succeed with a live PG server; got: {:?}",
        result.err()
    );
    // Verify the registry resolves the default estate.
    let registry = result.unwrap();
    let empty_args: BTreeMap<String, JsonValue> = BTreeMap::new();
    assert!(
        registry.resolve(&empty_args, "estateID").is_ok(),
        "resolve with absent estateID must return the default postgres estate"
    );
}

/// `register_postgres` opens an additional PostgreSQL estate on a live server.
#[test]
#[ignore = "live: requires a PostgreSQL server at PERSISTENCEKIT_PG_URL; run with -- --ignored under make pg-up"]
fn register_postgres_estate_is_routable_by_estate_id() {
    let url = pg_url();
    if crate::reexec::run_in_child() {
        return;
    }

    let scratch = ScratchDir::new("aria_mcp_persist_postgres_extra");
    genius_locus_kit::EstateCatalog::set_configuration_directory_override(Some(scratch.path().to_path_buf()));
    let mut registry = EstateRegistry::new_postgres(&url, "default-owner")
        .expect("default postgres open must succeed");
    let extra_uuid = registry
        .register_postgres(&url, "extra-owner")
        .expect("register_postgres must succeed with a live server");

    let args = args!["estateID" => extra_uuid.to_string().as_str()];
    let result = registry.resolve(&args, "estateID");
    assert!(
        result.is_ok(),
        "registered postgres estate must be resolvable by UUID"
    );
    assert_eq!(
        result.unwrap().estate_id,
        extra_uuid,
        "resolved estate_id must match the registered UUID"
    );
}
