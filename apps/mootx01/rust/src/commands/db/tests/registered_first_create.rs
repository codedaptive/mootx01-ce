// codechi:test rit
use super::*;

// S-268: selectors matched by the owner's registered lookup name that estate,
// so create and register refuse them before subsequent write effects. Each test
// establishes its scratch catalog first, excluding initial creation/adoption
// from the compared bytes. The backup resolver counts calls and refuses:
// these tests do not reach a real install-key backup.

#[test]
fn registered_first_create_exact_path_without_no_encrypt_refuses_before_key() {
    let s = established("registered-first-create-encrypted");
    let parent = s.dir.join("archive");
    std::fs::create_dir_all(&parent).unwrap();
    let dir = parent.join("vault");
    register_record("research", &dir);
    let before = catalog_bytes();
    let (result, resolver_calls) = create_trapped(&dir.display().to_string(), false);
    let err = result.err().unwrap_or_default();
    assert_eq!(err, "an estate named 'research' is already registered", "{err}");
    assert_eq!(resolver_calls, 0, "the refusal comes before the backup resolver");
    assert!(!dir.exists(), "no estate directory is made");
    assert_eq!(catalog_bytes(), before, "nothing is registered");
}

#[test]
fn registered_first_create_exact_path_with_no_encrypt_refuses_before_any_effect() {
    let s = established("registered-first-create-plaintext");
    let parent = s.dir.join("archive");
    std::fs::create_dir_all(&parent).unwrap();
    let dir = parent.join("vault");
    register_record("research", &dir);
    let before = catalog_bytes();
    let (result, resolver_calls) = create_trapped(&dir.display().to_string(), true);
    let err = result.err().unwrap_or_default();
    assert_eq!(err, "an estate named 'research' is already registered", "{err}");
    assert!(!dir.exists(), "no estate directory is made");
    assert_eq!(backup_entries(&s), 0, "no key or backup record is written");
    assert_eq!(resolver_calls, 0, "a plaintext create never resolves the backup location");
    assert_eq!(catalog_bytes(), before, "no second record named 'vault' is registered");
}

#[cfg(unix)]
#[test]
fn registered_first_create_aliased_absent_tail_refuses_before_any_effect() {
    let s = established("registered-first-create-linked");
    let real = s.dir.join("real");
    std::fs::create_dir_all(&real).unwrap();
    let dir = real.join("vault");
    register_record("research", &dir);
    let link = s.dir.join("link");
    std::os::unix::fs::symlink(&real, &link).unwrap();
    let before = catalog_bytes();
    let (result, resolver_calls) = create_trapped(&link.join("vault").display().to_string(), true);
    let err = result.err().unwrap_or_default();
    assert_eq!(err, "an estate named 'research' is already registered", "{err}");
    assert!(!dir.exists(), "no estate directory is made behind the link");
    assert_eq!(resolver_calls, 0, "a plaintext create never resolves the backup location");
    assert_eq!(catalog_bytes(), before, "nothing is registered");
}

/// The scratch parent itself supplies the case-folding evidence: a seeded
/// sentinel answers under its swapped spelling only on a folding volume.
/// The distinct-parent twin covers the other volume behaviour.
#[test]
fn registered_first_create_case_qualified_path_in_folding_parent_refuses_before_any_effect() {
    let s = established("registered-first-create-case");
    let real = s.dir.join("Estates");
    std::fs::create_dir_all(&real).unwrap();
    std::fs::write(real.join("CaseProbe"), b"").unwrap();
    if !real.join("caseprobe").is_file() {
        eprintln!("skipped: this host keeps letter case distinct in the estates parent, so the folded match does not run here; the distinct-case test runs instead");
        return;
    }
    let dir = real.join("Work");
    register_record("research", &dir);
    let variant = real.join("WORK");
    let before = catalog_bytes();
    let (result, resolver_calls) = create_trapped(&variant.display().to_string(), true);
    let err = result.err().unwrap_or_default();
    assert_eq!(err, "an estate named 'research' is already registered", "{err}");
    assert!(!dir.exists(), "no estate directory is made");
    assert_eq!(catalog_bytes(), before, "nothing is registered");
    assert_eq!(resolver_calls, 0, "a plaintext create never resolves the backup location");
}

/// Twin of the Swift `registeredFirstCreateCaseVariantWithoutProbeIsUnmatched`.
/// The prefix holds no probe name, so the registered lookup has no evidence
/// about letter case and compares the absent tail exactly: the variant is an
/// unmatched path on every host.
#[test]
fn registered_first_create_case_variant_without_probe_is_unmatched() {
    let s = established("registered-first-create-no-probe");
    let real = s.dir.join("Estates");
    std::fs::create_dir_all(&real).unwrap();
    register_record("research", &real.join("Work"));
    let variant = real.join("WORK");
    let variant_path = variant.display().to_string();
    assert_eq!(std::fs::read_dir(&real).unwrap().count(), 0, "the prefix holds no probe entry");
    let matched = EstateCatalog::open().unwrap().registered_record_selecting(&variant_path).unwrap().is_some();
    assert!(!matched, "no registered estate matches the variant before create");
    let before = catalog_bytes();
    let (result, resolver_calls) = create_trapped(&variant_path, true);
    result.expect("an unmatched variant creates a plaintext estate");
    let record = EstateRecord::with("WORK", &variant, EstateRecordKind::Transient, EstateBackend::Sqlite);
    assert_eq!(EstateCatalog::read_manifest(&record).unwrap().encryption, EstateManifestEncryption::Plaintext);
    assert_eq!(resolver_calls, 0, "a plaintext create never resolves the backup location");
    assert_eq!(catalog_bytes(), before, "a pathname create registers nothing");
}

/// The registered name is refused from its bare name whether or not its
/// directory exists: the refusal does not depend on the directory check.
#[test]
fn registered_first_create_bare_name_refuses_before_directory_check() {
    let s = established("registered-first-control-bare");
    let dir = s.dir.join("databases").join("work");
    register_record("work", &dir);
    let before = catalog_bytes();
    let (result, resolver_calls) = create_trapped("work", true);
    let err = result.err().unwrap_or_default();
    assert_eq!(err, "an estate named 'work' is already registered", "{err}");
    assert!(!dir.exists(), "no estate directory is made");
    assert_eq!(resolver_calls, 0, "a plaintext create never resolves the backup location");
    assert_eq!(catalog_bytes(), before, "nothing is registered");
}

/// The unmatched path still needs --no-encrypt: the owner's choice, not a
/// consequence of the registered record next door.
#[test]
fn registered_first_create_unmatched_path_without_no_encrypt_still_refuses_before_any_effect() {
    let s = established("registered-first-control-gate");
    let elsewhere = s.dir.join("elsewhere");
    std::fs::create_dir_all(&elsewhere).unwrap();
    register_record("research", &elsewhere.join("vault"));
    let dir = elsewhere.join("scratch");
    let (result, resolver_calls) = create_trapped(&dir.display().to_string(), false);
    let err = result.err().unwrap_or_default();
    assert!(err.contains("only a registered estate can be encrypted"), "{err}");
    assert!(!dir.exists(), "nothing is created on refusal");
    assert_eq!(resolver_calls, 0, "the gate refuses before the backup resolver");
}

/// A sibling of a registered estate is unmatched: it creates plaintext and
/// registers nothing.
#[test]
fn registered_first_create_unmatched_path_with_no_encrypt_creates_plaintext() {
    let s = established("registered-first-control-sibling");
    let elsewhere = s.dir.join("elsewhere");
    std::fs::create_dir_all(&elsewhere).unwrap();
    register_record("research", &elsewhere.join("vault"));
    let dir = elsewhere.join("scratch");
    let before = catalog_bytes();
    let (result, resolver_calls) = create_trapped(&dir.display().to_string(), true);
    result.expect("an unmatched path creates a plaintext estate");
    let record = EstateRecord::with("scratch", &dir, EstateRecordKind::Transient, EstateBackend::Sqlite);
    assert_eq!(EstateCatalog::read_manifest(&record).unwrap().encryption, EstateManifestEncryption::Plaintext);
    assert_eq!(resolver_calls, 0, "a plaintext create never resolves the backup location");
    assert_eq!(catalog_bytes(), before, "a pathname create registers nothing");
}

#[test]
fn registered_first_create_case_distinct_path_in_distinct_parent_is_unmatched() {
    let s = established("registered-first-create-case-distinct");
    let real = s.dir.join("Estates");
    std::fs::create_dir_all(&real).unwrap();
    std::fs::write(real.join("CaseProbe"), b"").unwrap();
    if real.join("caseprobe").is_file() {
        eprintln!("skipped: this host folds letter case in the estates parent, so the distinct-case branch does not run here; the folded-match test runs instead");
        return;
    }
    let dir = real.join("Work");
    register_record("research", &dir);
    let variant = real.join("WORK");
    let before = catalog_bytes();
    let (result, resolver_calls) = create_trapped(&variant.display().to_string(), true);
    result.expect("a case-sensitive volume has no match");
    assert!(variant.join(EstateCatalogNames::MANIFEST).is_file(), "the variant creates its own estate");
    let record = EstateRecord::with("WORK", &variant, EstateRecordKind::Transient, EstateBackend::Sqlite);
    assert_eq!(EstateCatalog::read_manifest(&record).unwrap().encryption, EstateManifestEncryption::Plaintext);
    assert_eq!(resolver_calls, 0, "a plaintext create never resolves the backup location");
    assert_eq!(catalog_bytes(), before, "a pathname create registers nothing");
}

#[test]
fn registered_first_create_exact_path_with_no_encrypt_exits_one() {
    let s = established("registered-first-refusal-create-plaintext");
    let dir = s.dir.join("estates").join("gate");
    register_record("gate", &dir);
    let before = catalog_bytes();
    let value = dir.display().to_string();
    assert_eq!(make(&s, &value, true, 0).unwrap_err(), "an estate named 'gate' is already registered");
    assert_eq!(
        run(DbCommand::Create { value, no_encrypt: true, no_sensitive_tiers: true }),
        ExitCode::from(1)
    );
    assert!(!dir.exists(), "no estate directory is made");
    assert_eq!(backup_entries(&s), 0, "no key or backup record is written");
    assert_eq!(catalog_bytes(), before, "nothing is registered");
}

#[test]
fn registered_first_create_exact_path_without_no_encrypt_names_duplicate() {
    let s = established("registered-first-refusal-create-encrypted");
    let dir = s.dir.join("estates").join("gate");
    register_record("gate", &dir);
    let before = catalog_bytes();
    let value = dir.display().to_string();
    assert_eq!(make(&s, &value, false, 0).unwrap_err(), "an estate named 'gate' is already registered");
    assert_eq!(
        run(DbCommand::Create { value, no_encrypt: false, no_sensitive_tiers: true }),
        ExitCode::from(1)
    );
    assert!(!dir.exists(), "no estate directory is made");
    assert_eq!(backup_entries(&s), 0, "no key or backup record is written");
    assert_eq!(catalog_bytes(), before, "nothing is registered");
}

#[cfg(unix)]
#[test]
fn registered_first_create_aliased_absent_tail_names_catalog_record() {
    let s = established("registered-first-refusal-create-linked");
    let real = s.dir.join("real");
    std::fs::create_dir_all(&real).unwrap();
    let alias = s.dir.join("alias");
    std::os::unix::fs::symlink(&real, &alias).unwrap();
    let dir = real.join("hub");
    register_record("work", &dir);
    let before = catalog_bytes();
    let value = alias.join("hub").display().to_string();
    assert_eq!(make(&s, &value, true, 0).unwrap_err(), "an estate named 'work' is already registered");
    assert_eq!(
        run(DbCommand::Create { value, no_encrypt: true, no_sensitive_tiers: true }),
        ExitCode::from(1)
    );
    assert!(!dir.exists(), "no estate directory is made behind the link");
    assert_eq!(backup_entries(&s), 0, "no key or backup record is written");
    assert_eq!(catalog_bytes(), before, "nothing is registered");
}
