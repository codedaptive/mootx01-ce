// codechi:test zit
//! The lattice builder's install of the mootai child, moved out of the lib's
//! `lattice_scorer_builder::tests`: integration (S-629 item 2), because the
//! product path launches a child process. The scenario re-runs a copy of this
//! test binary as the product executable, and the child it installs is checked
//! with `/bin/kill -0`. Unix only: the install fixture is a `#!/bin/sh` script.

#[cfg(all(feature="native-classifier", unix))]
use aria_mcp::child_launch_test_seams::lattice_scorer_build;
#[cfg(all(feature="native-classifier", unix))]
use aria_mcp::runtime::mootai_install_test_support::{assert_installed_sibling_child, scenario_root, write_lattice_config};

/// The lattice builder alone installs the sibling child before creating its scorer.
#[cfg(all(feature="native-classifier", unix))]
#[test]
fn lattice_builder_installs_beside_its_executable() {
    const NAME: &str = "lattice_builder_install_child_tests::lattice_builder_installs_beside_its_executable";
    let Some(root) = scenario_root(NAME) else { return; };
    write_lattice_config(&root);
    assert!(lattice_scorer_build(&root).is_some(), "the configured lattice scorer was not constructed");
    assert_installed_sibling_child(&root);
}
