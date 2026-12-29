// codechi:test rit
// A child of the construction module so it reaches the private
// `reference_expansion_limits_from` without widening its visibility.

use context_distill_lib::complete_content::ReferenceExpansionLimits;
use genius_locus_kit::EstateCatalog;
use super::reference_expansion_limits_from;
use crate::dispatcher::Dispatcher;
use crate::estate_registry::EstateRegistry;
use crate::test_scratch::ScratchDir;

#[test]
fn dispatcher_reference_expansion_limits_come_from_settings() {
    let configuration = ScratchDir::new("aria-mcp-reference-expansion-limits");
    std::fs::create_dir(configuration.path()).expect("create settings directory");
    let settings = serde_json::json!({
        "context_distill": {
            "reference_expansion_max_bytes": 4096,
            "reference_expansion_max_ratio": 7,
        },
    });
    std::fs::write(
        configuration.join("config.json"),
        serde_json::to_vec(&settings).expect("encode settings"),
    ).expect("write settings");
    assert_eq!(
        reference_expansion_limits_from(configuration.path()),
        ReferenceExpansionLimits::new(4096, 7),
    );

    // `Dispatcher::new` reads the configuration directory. Point this thread's
    // directory at the scratch settings so the construction reads them, not the
    // developer's. The expected literal is not the product default, so a
    // constructor that ignored the settings would fail here.
    EstateCatalog::set_configuration_directory_override(Some(configuration.path().to_path_buf()));
    let dispatcher = Dispatcher::new(EstateRegistry::new_inmemory(), "ARIA_MCP_Rust", "test", "test-serial", None);
    assert_eq!(dispatcher.reference_expansion_limits, ReferenceExpansionLimits::new(4096, 7));
}

#[test]
fn injected_reference_expansion_limits_override_settings() {
    let limits = ReferenceExpansionLimits::new(1, 1);
    let dispatcher = Dispatcher::new(EstateRegistry::new_inmemory(), "ARIA_MCP_Rust", "test", "test-serial", None)
        .with_reference_expansion_limits(limits);
    assert_eq!(dispatcher.reference_expansion_limits, limits);
}
