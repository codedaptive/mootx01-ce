// codechi:test zit
//! The installed sibling wins over argv[0]'s decoy. This is an integration
//! test because it launches a real process from a copied executable.
#![cfg(unix)]

use aria_mcp::child_launch_test_seams::ScratchDir;
use aria_mcp::runtime::mootai_install_test_support::{
    assert_installed_sibling_child, scenario_root, write_mootai_fixture,
};
use std::os::unix::process::CommandExt;
use std::process::Command;

#[test]
fn installs_sibling_of_current_exe_not_argv_zero() {
    const NAME: &str = "mootai_child_argv_zero_tests::installs_sibling_of_current_exe_not_argv_zero";
    if std::env::var("ARIA_MOOTAI_INSTALL_SCENARIO").as_deref() == Ok(NAME) {
        let root = scenario_root(NAME).unwrap();
        aria_mcp::runtime::configure_mootai_child_from_settings(Some(&root));
        assert_installed_sibling_child(&root);
        return;
    }

    let scratch = ScratchDir::new("mootai-child-current-exe");
    let decoy_scratch = ScratchDir::new("mootai-child-argv-zero");
    std::fs::create_dir(scratch.path()).unwrap();
    std::fs::create_dir(decoy_scratch.path()).unwrap();
    let root = scratch.canonical();
    let decoy = decoy_scratch.canonical();
    let executable = root.join("aria-install-tests");
    std::fs::copy(std::env::current_exe().unwrap(), &executable).unwrap();
    for dir in [&root, &decoy] {
        write_mootai_fixture(dir);
    }

    let output = std::panic::catch_unwind(|| {
        aria_mcp::build_serial::test_process::run_test_child(
            Command::new(&executable)
                .arg0(decoy.join("aria-install-tests"))
                .args(["--exact", NAME, "--nocapture", "--include-ignored", "--test-threads=1"])
                .env("ARIA_MOOTAI_INSTALL_SCENARIO", NAME)
                .env("ARIA_MOOTAI_INSTALL_ROOT", &root),
        )
    });
    assert!(
        !decoy.join("mootai.launches").exists(),
        "argv[0]'s sibling mootai was launched: {}",
        decoy.display()
    );
    let output = output.unwrap_or_else(|panic| std::panic::resume_unwind(panic));
    assert!(output.contains("installed sibling child proven"), "{output}");
}
