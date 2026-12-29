// codechi:test rit
//! commands/serve/tests/runtime_skip.rs — the runtime skip reporter's redaction and the known private paths.

use genius_locus_kit::EstateRecord;

/// A skipped mount's platform-log copy is one warning with every known private path
/// removed. Paths are replaced whole, longest first, so the database path and its
/// `.pre-encryption` aside leave no fragment. The `db.key` word is then redacted by
/// the word pass. The mount name stays, since the line shows it as recorded.
#[test]
fn runtime_skip_reporter_writes_only_one_redacted_warning() {
    use crate::core::platform_log::Level;
    let directory = "/tmp/Client Acme Merger/alpha";
    let database = format!("{directory}/estate.sqlite");
    let line = format!(
        "mootx01 serve: mount 'alpha' skipped: {database}.pre-encryption holds an estate; key db.key. lives in {directory}; run `mootx01 db unmount alpha`."
    );
    let private_paths = vec![directory.to_owned(), database];
    let mut logged: Vec<(Level, String)> = Vec::new();
    super::report_runtime_skipped_mount_to(&line, &private_paths, &mut |level, text| {
        logged.push((level, text.to_owned()));
    });
    assert_eq!(logged.len(), 1, "one platform-log warning per skipped mount");
    let (level, text) = &logged[0];
    assert_eq!(*level, Level::Warning);
    assert_eq!(
        text,
        "mootx01 serve: mount 'alpha' skipped: [private-path].pre-encryption holds an estate; key [private-path] lives in [private-path]; run `mootx01 db unmount alpha`."
    );
    for fragment in ["/", "Client", "Acme", "Merger", "estate.sqlite", "db.key"] {
        assert!(!text.contains(fragment), "the warning leaks {fragment:?}: {text}");
    }
}

/// Both skip paths print a path with `{:?}`, so the directory's literal spelling is
/// absent from their lines. The runtime skip's platform-log copy is one Warning with
/// each rendering removed whole; the CLI skip keeps its stderr line verbatim and
/// writes the same redacted Warning.
#[test]
fn runtime_skip_reporter_redacts_path_debug_with_one_warning() {
    use super::MountRecovery;
    use crate::core::platform_log::Level;
    let directory = "/srv/Client Acme \"Merger\"/vault";
    let database = format!("{directory}/estate.sqlite");
    let line = format!(
        "mootx01 serve: mount 'alpha' skipped: no estate at {:?}, aside {:?}; run `mootx01 db unmount alpha`.",
        std::path::Path::new(directory),
        std::path::Path::new(&database),
    );
    let mut logged: Vec<(Level, String)> = Vec::new();
    super::report_runtime_skipped_mount_to(&line, &[directory.to_owned(), database], &mut |level, text| {
        logged.push((level, text.to_owned()));
    });
    assert_eq!(
        logged,
        vec![(
            Level::Warning,
            "mootx01 serve: mount 'alpha' skipped: no estate at [private-path], aside [private-path]; run `mootx01 db unmount alpha`.".to_owned(),
        )]
    );

    let record = EstateRecord::new("alpha", directory);
    let typed = format!("no estate at {:?}", std::path::Path::new(directory));
    let mut printed: Vec<String> = Vec::new();
    let mut warnings: Vec<(Level, String)> = Vec::new();
    super::report_skipped_mount_to(
        "alpha",
        &typed,
        MountRecovery::Unmount,
        Some(&record),
        &mut |text| printed.push(text.to_owned()),
        &mut |level, text| warnings.push((level, text.to_owned())),
    );
    assert_eq!(
        printed,
        vec![format!("mootx01 serve: mount 'alpha' skipped: {typed}; run `mootx01 db unmount alpha`.")]
    );
    assert_eq!(
        warnings,
        vec![(
            Level::Warning,
            "mootx01 serve: mount 'alpha' skipped: no estate at [private-path]; run `mootx01 db unmount alpha`.".to_owned(),
        )]
    );
}

/// A directory whose bytes are not UTF-8 is written by `{:?}` as an escaped spelling,
/// not the lossy `Display` text. `known_private_paths` must hold that spelling, or the
/// platform-log copy keeps the directory's bytes.
#[cfg(unix)]
#[test]
fn known_private_paths_collects_actual_non_utf8_path_debug() {
    use std::os::unix::ffi::OsStringExt;
    let directory = std::path::PathBuf::from(std::ffi::OsString::from_vec(b"/srv/Client Acme \xff/vault".to_vec()));
    let record = EstateRecord::new("lab", &directory);
    let database = record.database_path();
    let known = super::known_private_paths(&record);
    for path in [&record.directory, &database] {
        let rendered = format!("{path:?}");
        assert!(known.contains(&rendered), "known paths lack {rendered}: {known:?}");
    }
}
