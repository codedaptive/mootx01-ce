// codechi:test zit
//! `admit` refuses a non-SQLite backend and a path that names no estate file as `InvalidConfiguration`.

use super::*;

// ─────────────────────────────────────────────────────────────────
// The file-path-only boundary (twin of the Swift refusals)
// ─────────────────────────────────────────────────────────────────

/// A backend that is not SQLite (in-memory, PostgreSQL) is
/// `InvalidConfiguration` from `admit`, as in the Swift port.
#[test]
fn admission_refuses_a_non_sqlite_backend_as_invalid_configuration() {
    let postgres = BackendConfiguration::Postgresql {
        connection_string: "postgresql://localhost/never-connected".to_string(),
        pool_size: 1,
        connection_timeout_secs: 1.0,
        idle_timeout_secs: 1.0,
    };
    let mut failures = Vec::new();
    for (label, backend) in [("in-memory backend", BackendConfiguration::InMemory), ("postgresql backend", postgres)] {
        failures.extend(not_refused_as_invalid_configuration(label, EstateConfiguration::new(uuid::Uuid::new_v4(), backend)));
    }
    assert_eq!(failures, Vec::<String>::new(), "a non-SQLite backend is InvalidConfiguration");
}

/// A SQLite path that names no estate file is `InvalidConfiguration` from
/// `admit`, and nothing is created: the empty path, `":memory:"`, a final
/// component `":memory:"` under a real parent (with and without a trailing
/// separator, as the Swift port's `lastPathComponent` rule), and a SQLite URI
/// (`file:`), which this port's URI-enabled open would otherwise read as an
/// in-memory database or a different file than the path names.
#[test]
fn admission_refuses_paths_that_name_no_estate_file() {
    let scratch = ScratchDir::new("adm_not_a_file");
    let backup = backup_in(&scratch);
    let dir = estates_in(&scratch);
    let under_dir = |rest: &str| format!("{}/{rest}", dir.to_string_lossy());
    let paths = [
        String::new(),
        ":memory:".to_string(),
        under_dir(":memory:"),
        under_dir(":memory:/"),
        "file::memory:".to_string(),
        format!("file:{}", under_dir("estate.sqlite")),
        format!("file:{}?mode=memory&cache=shared", under_dir("estate.sqlite")),
    ];
    let mut failures = Vec::new();
    for path in &paths {
        let mut config = config(Path::new(""), &backup, EstateEncryptionConfig::plaintext());
        config.backend = BackendConfiguration::Sqlite { path: path.clone(), busy_timeout_secs: BUSY_TIMEOUT_SECS };
        failures.extend(not_refused_as_invalid_configuration(&format!("path {path:?}"), config));
    }
    assert_eq!(failures, Vec::<String>::new(), "a path that names no estate file is InvalidConfiguration");
    assert_eq!(snapshot(&dir), BTreeMap::new(), "nothing was created in the estate directory");
    assert!(!exists(&backup_dir(&scratch)), "no backup record was created");
}
