// codechi:test zit
//! Entry-path test for `run_one_dreaming_cycle_with_after_open`: the cycle installs the sibling model child.

use super::run_one_dreaming_cycle_with_after_open;
use crate::estate_registry::EstateRegistry;
use crate::runtime::mootai_install_test_support::{assert_installed_sibling_child, scenario_root, write_lattice_config};

/// Entry-path characterization, not a per-site gate. The per-site gates are
/// lattice_builder_installs_beside_its_executable,
/// recall_builder_installs_beside_its_executable and
/// fact_extractor_builder_installs_beside_its_executable.
#[test]
fn dreaming_cycle_installs_the_sibling_child_through_its_builders() {
    const NAME: &str = "dream_runner::run_one_dreaming_cycle_with_after_open_tests::dreaming_cycle_installs_the_sibling_child_through_its_builders";
    let Some(root) = scenario_root(NAME) else { return; };
    write_lattice_config(&root);
    let estate = root.join("estate.sqlite");
    let path = estate.to_str().unwrap();
    let opening = crate::estate_registry::EstateOpening::TRANSIENT;
    let registry = EstateRegistry::new_sqlite_with(path, "install-test", opening.clone(), persistence_kit::EstateEncryptionConfig::plaintext()).unwrap();
    drop(registry);
    assert!(estate.is_file());
    run_one_dreaming_cycle_with_after_open(path, "install-test", opening, persistence_kit::EstateEncryptionConfig::plaintext(), 1_790_000_000.0, "install-test-session", || Ok(()))
        .unwrap();
    assert_installed_sibling_child(&root);
}

#[test]
fn dream_refuses_a_posture_mismatch_before_the_open() {
    use crate::dream_runner::DreamRunError;
    use crate::estate_registry::EstateOpening;
    use crate::test_scratch::ScratchDir;
    use persistence_kit::EstateEncryptionConfig;
    use std::collections::BTreeSet;

    let mut header = vec![0; 32];
    header[..16].copy_from_slice(b"SQLite format 3\0");
    let rows = [
        (
            "plaintext on non-plaintext",
            EstateEncryptionConfig::plaintext(),
            vec![0xA5; 32],
            "the request declares a plaintext estate, but the file is not a plaintext SQLite database (encrypted, or not a database). A mount does not change the posture: if the file is encrypted, request the encrypted posture.",
        ),
        (
            "encrypted on plaintext without key",
            EstateEncryptionConfig::full_database_with_key(vec![7; 32]),
            header,
            "the request declares an encrypted estate, but the file is a plaintext SQLite database. A mount does not change the posture: request the plaintext posture the file has, or have the owner encrypt the estate with mootx01 upgrade.",
        ),
    ];
    let mut failures = Vec::new();
    for (label, config, before, reason) in rows {
        let scratch = ScratchDir::new("dream-posture");
        std::fs::create_dir_all(scratch.path()).unwrap();
        let estate = scratch.join("estate.sqlite");
        std::fs::write(&estate, &before).unwrap();
        let entries_before: BTreeSet<_> = std::fs::read_dir(scratch.path()).unwrap()
            .map(|entry| entry.unwrap().file_name()).collect();
        let path = estate.to_str().unwrap();
        let mut after_open_ran = false;
        let result = run_one_dreaming_cycle_with_after_open(
            path, "test-owner", EstateOpening::TRANSIENT, config, 1_700_000_000.0,
            "dream-posture-session", || { after_open_ran = true; Ok(()) },
        );
        let expected = format!("aria-mcp: cannot open SQLite estate at {path:?}: {reason}");
        if !matches!(&result, Err(DreamRunError::EstateOpen(text)) if text == &expected) {
            failures.push(format!("{label}: expected {expected:?}, got {result:?}"));
        }
        if after_open_ran {
            failures.push(format!("{label}: after_open ran"));
        }
        if std::fs::read(&estate).ok().as_ref() != Some(&before) {
            failures.push(format!("{label}: estate bytes changed or could not be read"));
        }
        let entries_after: BTreeSet<_> = std::fs::read_dir(scratch.path()).unwrap()
            .map(|entry| entry.unwrap().file_name()).collect();
        if entries_after != entries_before {
            failures.push(format!("{label}: directory entries changed: {entries_before:?} -> {entries_after:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
