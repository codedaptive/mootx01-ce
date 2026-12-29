// codechi:test rit
//! The fact extractor builder's install of the mootai child, moved out of the
//! lib's `runtime::tests`: integration (S-629 item 2), because the product path
//! launches a child process. The scenario re-runs a copy of this test binary as
//! the product executable, and the child it installs is checked with `/bin/kill -0`.

#[cfg(unix)]
use aria_mcp::runtime::mootai_install_test_support::{assert_installed_sibling_child, scenario_root};

/// Extraction construction alone installs the child, without lattice or recall settings.
#[cfg(unix)]
#[test]
fn fact_extractor_builder_installs_beside_its_executable() {
    const NAME: &str = "fact_extractor_install_child_tests::fact_extractor_builder_installs_beside_its_executable";
    let Some(root) = scenario_root(NAME) else { return; };
    std::fs::write(root.join("config.json"), br#"{"fact_extraction":{"provider":"nuextract"}}"#).unwrap();
    let registry = aria_mcp::estate_registry::EstateRegistry::new_inmemory();
    let handle = registry.default.handle;
    {
        use genius_locus_kit::{EstatePreferenceKey, EstatePreferenceValue};
        let coord = registry.coord.lock().unwrap();
        coord.provision_preference(&handle, EstatePreferenceKey::FactExtraction, EstatePreferenceValue::On, 0).unwrap();
        coord.provision_preference(&handle, EstatePreferenceKey::FactExtractor, EstatePreferenceValue::Nuextract, 0).unwrap();
    }
    assert!(aria_mcp::runtime::build_fact_extraction_cycle(&registry.coord, handle, Some(&root), None).is_none());
    assert_installed_sibling_child(&root);
}
