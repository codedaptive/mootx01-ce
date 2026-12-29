// codechi:test rit
use aria_mcp::{estate_posture::EstatePosture, estate_registry::EstateRegistry};
use crate::scratch::ScratchDir;

#[test]
fn estate_registry_sqlite_created_at_uses_caller_now() {
    // The posture environment and configuration override are process-wide.
    if crate::reexec::run_in_child() {
        return;
    }
    std::env::remove_var(EstatePosture::ENVIRONMENT_KEY);
    let scratch = ScratchDir::new("estate-registry-created-at");
    genius_locus_kit::EstateCatalog::set_configuration_directory_override(Some(scratch.path().to_path_buf()));
    let path = scratch.join("estate.sqlite");
    let (registry, _) = EstateRegistry::new_sqlite_for_maintenance_with_report_at(
        path.to_str().unwrap(), "test-owner", 1_765_000_000_000,
    ).expect("open new estate");
    let manifest = registry.default.store.read_manifest().expect("read manifest");
    assert_eq!(
        (manifest.created_at, manifest.last_modified),
        (1_765_000_000_000, 1_765_000_000_000),
    );
}
