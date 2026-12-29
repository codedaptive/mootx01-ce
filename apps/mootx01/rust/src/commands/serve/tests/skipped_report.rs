// codechi:test rit
//! commands/serve/tests/skipped_report.rs — the CLI skipped-mount report's stderr line and redacted platform-log warning.

use genius_locus_kit::EstateRecord;

/// Designer ruling on R-301 with S-223 Q3: a skipped mount's report also reaches
/// the platform log, at warning level, because a resident or launchd serve's
/// stderr reaches nobody. Stderr gets the line verbatim; the warning gets the same
/// line through `redact_private_metadata_with_paths`, so a path in the typed message
/// never reaches syslog or the Event Log. Nothing about the report is fatal.
#[test]
fn a_skipped_mount_writes_its_stderr_line_verbatim_and_a_redacted_platform_log_warning() {
    use super::MountRecovery;
    use crate::core::platform_log::{redact_private_metadata_with_paths, Level};
    let typed = "no estate at /Users/someone/x";
    for recovery in [
        MountRecovery::Unmount,
        MountRecovery::RemoveArgument,
        MountRecovery::UnmountAndRemoveArgument,
        MountRecovery::NoCommand,
    ] {
        let mut printed: Vec<String> = Vec::new();
        let mut logged: Vec<(Level, String)> = Vec::new();
        super::report_skipped_mount_to(
            "lab",
            typed,
            recovery,
            None,
            &mut |line| printed.push(line.to_owned()),
            &mut |level, line| logged.push((level, line.to_owned())),
        );
        let line = super::skipped_mount_line("lab", typed, recovery);
        assert!(line.contains("/Users/someone/x"), "the stderr line keeps the path");
        assert_eq!(printed, vec![line.clone()], "one verbatim stderr line per skipped mount");
        let redacted = redact_private_metadata_with_paths(&line, &[]);
        assert!(!redacted.contains("/Users/"), "the warning carries no path");
        assert_eq!(logged, vec![(Level::Warning, redacted)], "one redacted platform-log warning");
    }
}

/// Security review F2 / change review A-05: a skipped mount whose directory holds
/// spaces leaves none of that directory in the platform-log warning. The record's
/// directory and database path are replaced whole before the word pass, so neither
/// a fragment such as `Acme` nor a `/` survives, for the missing-directory message
/// (the directory) and for a message naming the database's aside copy. stderr keeps
/// the line verbatim.
#[test]
fn a_skipped_mount_with_spaces_in_its_directory_leaks_no_fragment_to_the_platform_log() {
    use super::MountRecovery;
    use crate::core::platform_log::Level;
    let record = EstateRecord::new("lab", "/srv/Client Acme Merger/vault");
    let aside = format!("{}.pre-encryption holds an estate", record.database_path().display());
    for (typed, public) in [
        (
            super::mount_missing_message(&record.directory),
            "mootx01 serve: mount 'lab' skipped: no estate at [private-path]; run `mootx01 db unmount lab`.",
        ),
        (
            aside,
            "mootx01 serve: mount 'lab' skipped: [private-path].pre-encryption holds an estate; run `mootx01 db unmount lab`.",
        ),
    ] {
        let mut printed: Vec<String> = Vec::new();
        let mut logged: Vec<(Level, String)> = Vec::new();
        super::report_skipped_mount_to(
            "lab",
            &typed,
            MountRecovery::Unmount,
            Some(&record),
            &mut |line| printed.push(line.to_owned()),
            &mut |level, line| logged.push((level, line.to_owned())),
        );
        assert_eq!(printed, vec![super::skipped_mount_line("lab", &typed, MountRecovery::Unmount)], "stderr stays verbatim");
        assert!(printed[0].contains("/srv/Client Acme Merger/vault"), "stderr keeps the path: {}", printed[0]);
        assert_eq!(logged.len(), 1, "one platform-log warning");
        let (level, text) = &logged[0];
        assert_eq!(*level, Level::Warning);
        for fragment in ["/", "srv", "Client", "Acme", "Merger", "vault"] {
            assert!(!text.contains(fragment), "the warning leaks {fragment:?}: {text}");
        }
        assert_eq!(text, public);
    }
}

/// Security review Finding 2: a mount whose directory is reached through a
/// symbolic link can be printed under its resolved spelling. The record's known
/// paths carry that spelling too (`known_private_paths`, `fs::canonicalize`), so a
/// resolved path with spaces in it is replaced whole and leaves no fragment, for
/// the directory and for the database path. stderr keeps the line as written.
#[cfg(unix)]
#[test]
fn a_skipped_mount_reached_through_a_symlink_leaks_no_fragment_of_its_resolved_path() {
    use super::MountRecovery;
    use crate::core::platform_log::Level;
    let root = std::env::temp_dir().join(format!("mootx01-skip-symlink-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let target = root.join("Client Acme Merger").join("vault");
    std::fs::create_dir_all(&target).unwrap();
    std::fs::write(target.join("estate.sqlite"), b"").unwrap();
    let link = root.join("lab-link");
    std::os::unix::fs::symlink(&target, &link).unwrap();
    let record = EstateRecord::new("lab", &link);
    let resolved = std::fs::canonicalize(&record.directory).unwrap();
    assert_ne!(resolved, record.directory, "the link resolves to another spelling");
    assert!(resolved.display().to_string().contains("Client Acme Merger"), "with spaces: {}", resolved.display());
    let aside = format!("{}.pre-encryption holds an estate", resolved.join("estate.sqlite").display());
    for (typed, public) in [
        (
            super::mount_missing_message(&resolved),
            "mootx01 serve: mount 'lab' skipped: no estate at [private-path]; run `mootx01 db unmount lab`.",
        ),
        (
            aside,
            "mootx01 serve: mount 'lab' skipped: [private-path].pre-encryption holds an estate; run `mootx01 db unmount lab`.",
        ),
    ] {
        let mut printed: Vec<String> = Vec::new();
        let mut logged: Vec<(Level, String)> = Vec::new();
        super::report_skipped_mount_to(
            "lab",
            &typed,
            MountRecovery::Unmount,
            Some(&record),
            &mut |line| printed.push(line.to_owned()),
            &mut |level, line| logged.push((level, line.to_owned())),
        );
        assert!(printed[0].contains("Client Acme Merger"), "stderr keeps the resolved path: {}", printed[0]);
        assert_eq!(logged.len(), 1, "one platform-log warning");
        let (level, text) = &logged[0];
        assert_eq!(*level, Level::Warning);
        let scratch = root.file_name().unwrap().to_string_lossy().into_owned();
        for fragment in ["/", "Client", "Acme", "Merger", "vault", scratch.as_str()] {
            assert!(!text.contains(fragment), "the warning leaks {fragment:?}: {text}");
        }
        assert_eq!(text, public);
    }
    std::fs::remove_dir_all(&root).unwrap();
}
