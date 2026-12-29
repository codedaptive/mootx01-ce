// codechi:test rit
//! Repair gate (d): a removal that fails stops the upgrade, on the estate-only route
//! and on the convergence route, and leaves the declaration as it was.

use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::{Output, Stdio};

use super::estate_setup::{estate_record, v118_plaintext_without_database};
use super::install_run::install_command;
use super::scratch::{backup_folder, run, set_mode, stderr_of, stdout_of, Scratch, ESTATE, ESTATE_DATABASE};

/// Restores a directory's permission bits when dropped. A test that makes the
/// estate directory unwritable holds one, so a failed assertion or a panic still
/// leaves the scratch tree removable.
struct RestoreMode {
    path: PathBuf,
    mode: u32,
}

impl Drop for RestoreMode {
    fn drop(&mut self) {
        let _ = std::fs::set_permissions(&self.path, std::fs::Permissions::from_mode(self.mode));
    }
}

/// Gate (d), route level: the repair's removal fails. The estate directory is made
/// unwritable (0555), so the real `remove_manifest` cannot unlink `estate.json` and
/// returns `UnwritableCatalog`. The repair must fail closed: upgrade exits non-zero, a
/// line names the estate and its directory, the declaration bytes are unchanged, and
/// no key, key backup or database file is made. The mode is restored by a guard, on
/// panic too. Root writes through a 0555 directory, so the test is skipped under root,
/// as the install refusal tests are. Real binary subprocesses.
#[test]
fn upgrade_v118_plaintext_declaration_with_unremovable_manifest_fails_closed() {
    // SAFETY: geteuid has no preconditions; root writes through a 0555 directory regardless.
    if unsafe { libc::geteuid() } == 0 {
        eprintln!("skipped: root writes through a 0555 directory, so the unremovable case cannot be set up");
        return;
    }
    let s = Scratch::new();
    v118_plaintext_without_database(&s);
    let record = estate_record(&s);
    let declared = std::fs::read(record.manifest_path()).expect("setup: read the declaration");
    let directory = s.estate_dir();
    let original_mode = std::fs::metadata(&directory).expect("setup: stat the estate directory").permissions().mode() & 0o777;
    set_mode(&directory, 0o555);
    let _restore = RestoreMode { path: directory.clone(), mode: original_mode };

    let upgrade = run(&s, &["upgrade", "--backfill-only", "--db", ESTATE]);
    let output = format!("{}{}", stdout_of(&upgrade), stderr_of(&upgrade));
    assert!(!upgrade.status.success(), "a failed removal fails the upgrade:\n{output}");
    let directory_text = directory.display().to_string();
    assert!(
        output.lines().any(|line| line.contains(ESTATE) && line.contains(&directory_text)),
        "a line names the estate and its directory:\n{output}"
    );
    // Port parity with Swift: both ports print this failure line byte for byte.
    let failure_line = format!("stale plaintext declaration not repaired for estate '{ESTATE}' at {directory_text}: ");
    assert!(
        stdout_of(&upgrade).contains(&failure_line),
        "stdout carries the shared failure line `{failure_line}`:\n{output}"
    );
    assert_refresh_manifest_failed_first(&upgrade);
    assert_eq!(
        std::fs::read(record.manifest_path()).expect("estate.json still reads"),
        declared,
        "estate.json bytes are unchanged"
    );
    assert!(!s.key_path().exists(), "no db.key is made");
    assert!(!s.estate_dir().join(ESTATE_DATABASE).exists(), "no database file is made");
    assert!(!backup_folder(&s).exists(), "no key backup is made");
}

/// The real entry's report of a failed `refresh-manifest` step: stderr carries
/// the typed step failure naming that step, with the rerun advice, and no later
/// estate step ran. With the database absent most later steps are silent no-ops,
/// so the check is the model-package step, which prints a `model packages:` line
/// on every route whenever it runs (`install_shipped_defaults`).
fn assert_refresh_manifest_failed_first(upgrade: &Output) {
    let (stdout, stderr) = (stdout_of(upgrade), stderr_of(upgrade));
    assert_ne!(upgrade.status.code(), Some(0), "the step failure exits non-zero:\n{stdout}\n{stderr}");
    let typed: Vec<&str> = stderr.lines().filter(|line| line.starts_with("upgrade estate step ")).collect();
    assert_eq!(typed.len(), 1, "exactly one typed step failure on stderr:\n{stderr}");
    assert!(typed[0].starts_with("upgrade estate step refresh-manifest failed: "),
        "the typed failure names the refresh-manifest step:\n{stderr}");
    assert!(typed[0].ends_with(". Run `mootx01 upgrade` to retry."), "a rerun can clear this failure:\n{stderr}");
    assert!(!stdout.contains("model packages: "), "no estate step after refresh-manifest runs:\n{stdout}");
}

/// Gate (d), convergence route: the same unremovable declaration on the route plain
/// `mootx01 upgrade` takes, `upgrade --converge-only`, whose estate steps run inside
/// `run_convergence`. The repair's failure must fail that route too: upgrade exits
/// non-zero, stdout carries the shared failure line, the declaration bytes are
/// unchanged, and no key or database file is made.
///
/// The run stays inside the scratch tree. `--no-restart` skips the service restart.
/// The install routine's required-model step fetches through `curl` and its plugin
/// step consults the `codex` CLI, both found on PATH, so PATH is an empty scratch
/// directory: neither program is found, the network is never reached, and each step
/// reports its refusal and goes on to the estate steps. CODEX_HOME is removed so no
/// registry outside HOME is named. Root writes through a 0555 directory, so the test
/// is skipped under root. Real binary subprocesses.
#[test]
fn upgrade_converge_only_with_unremovable_manifest_fails_closed() {
    // SAFETY: geteuid has no preconditions; root writes through a 0555 directory regardless.
    if unsafe { libc::geteuid() } == 0 {
        eprintln!("skipped: root writes through a 0555 directory, so the unremovable case cannot be set up");
        return;
    }
    let s = Scratch::new();
    v118_plaintext_without_database(&s);
    let record = estate_record(&s);
    let declared = std::fs::read(record.manifest_path()).expect("setup: read the declaration");
    let directory = s.estate_dir();
    let original_mode = std::fs::metadata(&directory).expect("setup: stat the estate directory").permissions().mode() & 0o777;
    let empty_path = s.root.join("empty-path");
    std::fs::create_dir_all(&empty_path).expect("setup: create the empty PATH directory");
    set_mode(&directory, 0o555);
    let _restore = RestoreMode { path: directory.clone(), mode: original_mode };

    let upgrade = install_command(&s, &["upgrade", "--converge-only", "--no-restart", "--db", ESTATE])
        .env("PATH", &empty_path)
        .env_remove("CODEX_HOME")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .expect("spawn mootx01");
    let output = format!("{}{}", stdout_of(&upgrade), stderr_of(&upgrade));
    assert!(!upgrade.status.success(), "a failed removal fails the convergence route:\n{output}");
    let directory_text = directory.display().to_string();
    let failure_line = format!("stale plaintext declaration not repaired for estate '{ESTATE}' at {directory_text}: ");
    assert!(
        stdout_of(&upgrade).contains(&failure_line),
        "stdout carries the shared failure line `{failure_line}`:\n{output}"
    );
    // The convergence route's hook runs the same estate steps: the same typed
    // failure, and no later step (the model-package step included) ran.
    assert_refresh_manifest_failed_first(&upgrade);
    assert_eq!(
        std::fs::read(record.manifest_path()).expect("estate.json still reads"),
        declared,
        "estate.json bytes are unchanged"
    );
    assert!(!s.key_path().exists(), "no db.key is made");
    assert!(!s.estate_dir().join(ESTATE_DATABASE).exists(), "no database file is made");
}
