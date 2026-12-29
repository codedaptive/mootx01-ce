// codechi:test rit
use super::*;

#[test]
fn registered_first_register_bare_name_refused_before_missing_manifest() {
    let s = established("registered-first-register-bare");
    register_record("work", &s.dir.join("databases").join("work"));
    let before = catalog_bytes();
    let err = register("work").err().unwrap_or_default();
    assert_eq!(err, "an estate named 'work' is already registered", "{err}");
    assert_eq!(catalog_bytes(), before, "nothing is registered again");
}

#[test]
fn registered_first_register_path_refused_before_missing_manifest() {
    let s = established("registered-first-register-missing");
    let parent = s.dir.join("archive");
    std::fs::create_dir_all(&parent).unwrap();
    let dir = parent.join("vault");
    register_record("research", &dir);
    let before = catalog_bytes();
    let err = register(&dir.display().to_string()).err().unwrap_or_default();
    assert_eq!(err, "an estate named 'research' is already registered", "{err}");
    assert_eq!(catalog_bytes(), before, "no record named 'vault' is added");
}

#[test]
fn registered_first_register_path_refused_before_invalid_manifest_is_read() {
    let s = established("registered-first-register-invalid");
    let parent = s.dir.join("archive");
    let dir = parent.join("vault");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(EstateCatalogNames::MANIFEST), "not a manifest").unwrap();
    register_record("research", &dir);
    let before = catalog_bytes();
    let err = register(&dir.display().to_string()).err().unwrap_or_default();
    assert_eq!(err, "an estate named 'research' is already registered", "{err}");
    assert_eq!(catalog_bytes(), before, "no record named 'vault' is added");
}

#[test]
fn registered_first_register_valid_registered_path_refuses_as_registered() {
    let s = established("registered-first-register-valid");
    let dir = s.dir.join("archive").join("vault");
    make(&s, &dir.display().to_string(), true, 0).unwrap();
    register_record("research", &dir);
    let before = catalog_bytes();
    let err = register(&dir.display().to_string()).err().unwrap_or_default();
    assert_eq!(err, "an estate named 'research' is already registered", "{err}");
    assert_eq!(catalog_bytes(), before, "no record named 'vault' is added");
}

#[test]
fn registered_first_register_valid_unmatched_path_registers() {
    let s = established("registered-first-control-register");
    let dir = s.dir.join("archive").join("vault");
    make(&s, &dir.display().to_string(), true, 0).unwrap();
    register(&dir.display().to_string()).expect("an unmatched valid estate registers");
    let registered = EstateCatalog::open().unwrap().record_named("vault").map(|r| r.directory.clone());
    assert_eq!(registered, Some(dir));
}

#[test]
fn registered_first_register_unmatched_path_keeps_missing_manifest_line() {
    let s = established("registered-first-refusal-register-unmatched");
    let dir = s.dir.join("estates").join("nomanifest");
    std::fs::create_dir_all(&dir).unwrap();
    let before = catalog_bytes();
    let value = dir.display().to_string();
    assert_eq!(
        register(&value).unwrap_err(),
        format!("no estate at {}: its estate.json is missing", dir.display())
    );
    assert_eq!(run(DbCommand::Register { value }), ExitCode::from(1));
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0, "the estate directory remains empty");
    assert_eq!(backup_entries(&s), 0, "no key or backup record is written");
    assert_eq!(catalog_bytes(), before, "nothing is registered");
}
