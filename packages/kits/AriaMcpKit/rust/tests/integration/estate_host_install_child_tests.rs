// codechi:test rit
//! The estate host's install of the mootai child through its builders, moved
//! out of the lib's `estate_host::tests`: integration (S-629 item 2), because
//! the product path launches a child process. The scenario re-runs a copy of
//! this test binary as the product executable, and the child it installs is
//! checked with `/bin/kill -0`.

#[cfg(all(feature = "native-classifier", unix))]
use std::sync::Arc;

#[cfg(all(feature = "native-classifier", unix))]
use aria_mcp::estate_host::{EstateHost, EstateHostConfig, EstateHostOwnership, GovernorPoolPaths};
#[cfg(all(feature = "native-classifier", unix))]
use aria_mcp::estate_registry::EstateRegistry;
#[cfg(all(feature = "native-classifier", unix))]
use aria_mcp::runtime::mootai_install_test_support::{assert_installed_sibling_child, scenario_root, write_lattice_config};

/// Entry-path characterization, not a per-site gate. The per-site gates are
/// lattice_builder_installs_beside_its_executable,
/// recall_builder_installs_beside_its_executable and
/// fact_extractor_builder_installs_beside_its_executable.
#[cfg(all(feature = "native-classifier", unix))]
#[test]
fn host_launch_installs_the_sibling_child_through_its_builders() {
    use genius_locus_kit::lattice_scoring::{LatticeApplyDisposition, LatticeApplyRequest};
    const NAME: &str = "estate_host_install_child_tests::host_launch_installs_the_sibling_child_through_its_builders";
    let Some(root) = scenario_root(NAME) else { return; };
    write_lattice_config(&root);
    let registry = EstateRegistry::new_inmemory();
    let estate = registry.open_mount(aria_mcp::server::RuntimeEstate::InMemory {
        opening: aria_mcp::estate_registry::EstateOpening::TRANSIENT,
    }).unwrap();
    let handle = estate.handle;
    let coord = Arc::clone(&estate.coord);
    let request = LatticeApplyRequest { result_id: "absent-result".into(), source_id: "absent-source".into(),
        expected_source_revision_digest: "absent-revision".into() };
    let disposition = || coord.lock().unwrap().apply_active_lattice_scores(
        &handle, std::slice::from_ref(&request), "install-test", 0).unwrap()[0].disposition;
    assert_eq!(disposition(), LatticeApplyDisposition::Refused);
    let mut config = EstateHostConfig::new(EstateHostOwnership::Caller, 0);
    config.pool_paths = Some(GovernorPoolPaths { dir: root.join("pool"), table_artifact: root.join("WordClassTable.json") });
    config.settings_directory = Some(root.to_owned());
    let mut host = EstateHost::new(estate, config);
    host.start().unwrap();
    assert_eq!(disposition(), LatticeApplyDisposition::Stale, "the host activated no lattice scorer");
    eprintln!("lattice scorer activation proven");
    assert_installed_sibling_child(&root);
    let report = host.stop();
    assert_eq!(host.live_worker_count(), 0, "{report:?}");
}
