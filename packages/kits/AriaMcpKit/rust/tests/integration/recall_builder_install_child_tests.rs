// codechi:test zit
//! The recall-compression builder's install of the mootai child, moved out of
//! the lib's `recall_compression_builder::tests`: integration (S-629 item 2),
//! because the product path launches a child process. The scenario re-runs a
//! copy of this test binary as the product executable, and the child it
//! installs is checked with `/bin/kill -0`.

#[cfg(all(feature="native-recall-compression", unix))]
use aria_mcp::child_launch_test_seams::{fixture_at, recall_compression_build as build};
#[cfg(all(feature="native-recall-compression", unix))]
use serde_json::json;

/// Installation precedes tokenizer validation, even when the scorer is unavailable.
/// Rust only: Swift splits the install by precision, and its counterpart recallBuilderInstallsBesideItsExecutableForFP16 has no Rust twin (R-191).
#[cfg(feature="native-recall-compression")]
#[cfg(unix)]
#[test]
fn recall_builder_installs_beside_its_executable() {
    use aria_mcp::runtime::mootai_install_test_support::{assert_installed_sibling_child, scenario_root};
    const NAME: &str = "recall_builder_install_child_tests::recall_builder_installs_beside_its_executable";
    let Some(root) = scenario_root(NAME) else { return; };
    let value = fixture_at(&root);
    std::fs::write(root.join("config.json"), serde_json::to_vec(&json!({"recall_compression": value})).unwrap()).unwrap();
    let scorer = build(&root).expect("enabled request must remain visible");
    assert!(scorer.count_budget_tokens("test").unwrap_err().contains("invalid tokenizer package"));
    assert_installed_sibling_child(&root);
}
