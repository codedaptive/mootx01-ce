//! scenario_root.rs — the install scenario's root: runs the scenario in a fresh copy of the
//! test executable, or, inside that copy, returns the folder the copy runs from.

use crate::test_scratch::ScratchDir;

use super::write_mootai_fixture;

pub fn scenario_root(name: &str) -> Option<std::path::PathBuf> {
    if std::env::var("ARIA_MOOTAI_INSTALL_SCENARIO").as_deref() != Ok(name) {
        run_install_subprocess(name);
        return None;
    }
    let executable = std::env::current_exe().unwrap();
    let root = executable.parent().unwrap().to_owned();
    assert_eq!(root, std::path::Path::new(&std::env::var("ARIA_MOOTAI_INSTALL_ROOT").unwrap()));
    assert!(crate::process_model_runtime::mootai_child().is_none(), "the subprocess must start with no installed child");
    Some(root)
}

fn run_install_subprocess(name: &str) {
    use std::process::Command;

    let scratch = ScratchDir::new("mootai-child-install");
    std::fs::create_dir(scratch.path()).unwrap();
    let root = scratch.canonical();
    let executable = root.join("aria-install-tests");
    // The builder resolves mootai beside current_exe, so a distinct copy is
    // load-bearing. Its first-wins child slot is read by every model builder.
    std::fs::copy(std::env::current_exe().unwrap(), &executable).unwrap();
    write_mootai_fixture(&root);
    // Bound the scenario's exit with the shared hang backstop; output
    // collection also has a deadline after the child exits.
    let output = crate::build_serial::test_process::run_test_child(Command::new(&executable)
        .args(["--exact", name, "--nocapture", "--include-ignored", "--test-threads=1"])
        .env("ARIA_MOOTAI_INSTALL_SCENARIO", name)
        .env("ARIA_MOOTAI_INSTALL_ROOT", &root));
    assert!(output.contains("installed sibling child proven"), "{output}");
    assert!(output.lines().any(|line| line.starts_with("test result: ok. 1 passed; 0 failed;")), "{output}");
    eprintln!("{output}");
}
