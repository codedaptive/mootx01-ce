// codechi:test rit
use std::collections::BTreeMap;

use aria_mcp::{estate_posture::EstatePosture, estate_registry::EstateRegistry};
use serving_lib::JsonValue;
use crate::scratch::ScratchDir;

macro_rules! existing_sqlite_cases {
    ($($name:ident: $provider:expr),+ $(,)?) => {$ (
        #[test]
        fn $name() {
            if crate::reexec::run_in_child() { return; }
            std::env::remove_var(EstatePosture::ENVIRONMENT_KEY);
            let scratch = ScratchDir::new("sqlite-reopen-existing-provider");
            genius_locus_kit::EstateCatalog::set_configuration_directory_override(Some(scratch.path().to_path_buf()));
            let path = scratch.join("estate.sqlite");
            let path = path.to_str().unwrap();
            {
                let original = EstateRegistry::new_sqlite(path, "test-owner").unwrap();
                original.default.coord.lock().unwrap().provision_embedding_provider(&original.default.handle, $provider).unwrap();
            }
            let reopened = EstateRegistry::new_sqlite(path, "test-owner").unwrap();
            assert_eq!(reopened.default.coord.lock().unwrap().provisioned_embedding_provider(&reopened.default.handle).unwrap().as_deref(), Some($provider));
        }
    )+};
}

existing_sqlite_cases! {
    sqlite_reopen_preserves_named_provider: "apple-nl-v1",
    sqlite_reopen_preserves_cleared_provider: "",
}

#[test]
fn register_inmemory_provisions_new_estate() {
    if crate::reexec::run_in_child() { return; }
    std::env::remove_var(EstatePosture::ENVIRONMENT_KEY);
    let scratch = ScratchDir::new("register-inmemory-provider");
    genius_locus_kit::EstateCatalog::set_configuration_directory_override(Some(scratch.path().to_path_buf()));
    let mut registry = EstateRegistry::new_inmemory();
    let id = registry.register_inmemory("test-owner");
    let args = BTreeMap::from([("estateID".to_string(), JsonValue::try_from(serde_json::json!(id.to_string())).unwrap())]);
    let estate = registry.resolve(&args, "estateID").unwrap();
    assert_eq!(estate.coord.lock().unwrap().provisioned_embedding_provider(&estate.handle).unwrap().as_deref(), Some("encoder"));
}

#[test]
#[ignore = "live: requires a PostgreSQL server at PERSISTENCEKIT_PG_URL; run with -- --ignored under make pg-up"]
fn register_postgres_preserves_cleared_provider() {
    let url = std::env::var("PERSISTENCEKIT_PG_URL").ok().filter(|url| !url.is_empty())
        .expect("PERSISTENCEKIT_PG_URL must name a live PostgreSQL server (make pg-up) for this ignored live test");
    if crate::reexec::run_in_child() { return; }
    std::env::remove_var(EstatePosture::ENVIRONMENT_KEY);
    let scratch = ScratchDir::new("register-postgres-provider");
    genius_locus_kit::EstateCatalog::set_configuration_directory_override(Some(scratch.path().to_path_buf()));
    let mut registry = EstateRegistry::new_postgres(&url, "test-owner").unwrap();
    registry.default.coord.lock().unwrap().provision_embedding_provider(&registry.default.handle, "").unwrap();
    let id = registry.register_postgres(&url, "test-owner").unwrap();
    let args = BTreeMap::from([("estateID".to_string(), JsonValue::try_from(serde_json::json!(id.to_string())).unwrap())]);
    let estate = registry.resolve(&args, "estateID").unwrap();
    assert_eq!(estate.coord.lock().unwrap().provisioned_embedding_provider(&estate.handle).unwrap().as_deref(), Some(""));
}
