// codechi:test rit
use super::*;

// The R-14 twins of DbRefusalExitCodeTests assert each complete Err text
// and drive the dispatcher to prove exit 1. Create either refuses before
// backup resolution or is plaintext, so run() never reaches a user's key
// backup; --no-sensitive-tiers also prevents terminal password prompts.

#[test]
fn create_already_registered_exits_one() {
    let s = configuration("refusal-create-registered");
    make(&s, "work", true, 0).unwrap();
    let err = make(&s, "work", true, 0).unwrap_err();
    assert_eq!(err, "an estate named 'work' is already registered");
    assert_eq!(
        run(DbCommand::Create { value: "work".into(), no_encrypt: true, no_sensitive_tiers: true }),
        ExitCode::from(1)
    );
}

#[test]
fn create_unregistered_path_without_no_encrypt_exits_one() {
    let s = configuration("refusal-create-unregistered");
    let directory = s.dir.join("elsewhere/gate");
    let value = directory.display().to_string();
    let err = make(&s, &value, false, 0).unwrap_err();
    assert_eq!(
        err,
        format!(
            "'{}' would be an unregistered estate, and only a registered estate can be encrypted. Pass --no-encrypt, or create it by name and register it.",
            directory.display()
        )
    );
    assert_eq!(
        run(DbCommand::Create { value, no_encrypt: false, no_sensitive_tiers: true }),
        ExitCode::from(1)
    );
    assert!(!directory.exists(), "nothing is created on refusal");
}

#[test]
fn create_existing_directory_exits_one() {
    let s = configuration("refusal-create-existing");
    make(&s, "work", true, 0).unwrap();
    let existing = open_catalog().unwrap().directory_for_bare_name("dup");
    std::fs::create_dir_all(&existing).unwrap();
    let err = make(&s, "dup", false, 0).unwrap_err();
    assert_eq!(err, format!("'{}' already exists; delete it or choose another name", existing.display()));
    assert_eq!(
        run(DbCommand::Create { value: "dup".into(), no_encrypt: false, no_sensitive_tiers: true }),
        ExitCode::from(1)
    );
    assert!(existing.exists(), "the existing directory is left in place");
}

#[test]
fn create_failed_nothing_created_exits_one() {
    let s = configuration("refusal-create-nothing");
    // A plaintext create takes the non-minted cleanup branch: the manifest hook
    // fails, the directory removal hook is unset, so the real removal runs and
    // completes.
    let _hooks = create_cleanup_hooks::Guard::install(
        Box::new(|_| Err("stub manifest failure".to_string())),
        Box::new(|_| Ok(())),
    );
    let err = make(&s, "gate", true, 0).unwrap_err();
    assert_eq!(
        err,
        "could not prepare estate 'gate': stub manifest failure. Nothing was created. Use --no-encrypt to create an unencrypted estate."
    );
    assert_eq!(
        run(DbCommand::Create { value: "gate".into(), no_encrypt: true, no_sensitive_tiers: true }),
        ExitCode::from(1)
    );
    let directory = open_catalog().unwrap().directory_for_bare_name("gate");
    assert!(!directory.exists(), "completed cleanup leaves no estate directory");
}

#[test]
fn create_failed_cleanup_incomplete_exits_one() {
    let s = configuration("refusal-create-incomplete");
    let _hooks = create_cleanup_hooks::Guard::install(
        Box::new(|_| Err("stub manifest failure".to_string())),
        Box::new(|_| Ok(())),
    )
    .with_directory_removal(Box::new(|_| Err("stub removal failure".to_string())));
    let err = make(&s, "gate", true, 0).unwrap_err();
    assert_eq!(
        err,
        "could not prepare estate 'gate': stub manifest failure. Cleanup did not finish: stub removal failure"
    );
    // `gate` remains after incomplete cleanup. A fresh name reaches the same
    // injected cleanup failure, rather than the existing-directory refusal.
    assert_eq!(
        run(DbCommand::Create { value: "dispatcher-gate".into(), no_encrypt: true, no_sensitive_tiers: true }),
        ExitCode::from(1)
    );
    let directory = open_catalog().unwrap().directory_for_bare_name("gate");
    assert!(directory.exists(), "the directory stays when its removal fails");
}
