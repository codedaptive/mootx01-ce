// codechi:test rit
use super::*;

#[test]
fn register_needs_a_manifest_and_unregister_keeps_files() {
    let s = configuration("register");
    let elsewhere = s.dir.join("elsewhere");
    let value = format!("{}/scratch", elsewhere.display());
    assert!(register(&value).unwrap_err().contains("is missing"));

    make(&s, &value, true, 0).unwrap();
    register(&value).unwrap();
    let record = EstateCatalog::open().unwrap().record_named("scratch").unwrap().clone();
    assert_eq!(record.directory, elsewhere.join("scratch"));

    unregister("scratch").unwrap();
    assert!(EstateCatalog::open().unwrap().record_named("scratch").is_none());
    assert!(record.manifest_path().exists(), "files untouched");
    assert!(unregister("scratch").unwrap_err().contains("is registered"));
}

#[test]
fn open_activates_registered_names_only() {
    let s = configuration("open");
    make(&s, "work", true, 0).unwrap();
    assert!(open("nope").unwrap_err().contains("no estate named"));
    assert!(open(&format!("{}/work", s.dir.display())).unwrap_err().contains("takes a registered name"));
    open("work").unwrap();
    assert_eq!(EstateCatalog::open().unwrap().active().name, "work");
}

#[test]
fn register_missing_manifest_exits_one() {
    let s = configuration("refusal-register-manifest");
    let directory = s.dir.join("estates/nomanifest");
    std::fs::create_dir_all(&directory).unwrap();
    let value = directory.display().to_string();
    let err = register(&value).unwrap_err();
    assert_eq!(err, format!("no estate at {}: its estate.json is missing", directory.display()));
    assert_eq!(run(DbCommand::Register { value }), ExitCode::from(1));
}

#[test]
fn unregister_unknown_exits_one() {
    let _s = configuration("refusal-unregister-unknown");
    let err = unregister("ghost").unwrap_err();
    assert_eq!(err, "no estate named 'ghost' is registered. Run `mootx01 db list`.");
    assert_eq!(run(DbCommand::Unregister { name: "ghost".into() }), ExitCode::from(1));
}

#[test]
fn open_pathname_exits_one() {
    let s = configuration("refusal-open-pathname");
    let value = format!("{}/ghost", s.dir.display());
    let err = open(&value).unwrap_err();
    assert_eq!(
        err,
        format!("`db open` takes a registered name; register '{value}' first with `mootx01 db register`, or attach it for one invocation with `--db {value}`.")
    );
    assert_eq!(run(DbCommand::Open { name: value }), ExitCode::from(1));
}

#[test]
fn open_unknown_exits_one() {
    let _s = configuration("refusal-open-unknown");
    let err = open("ghost").unwrap_err();
    assert_eq!(err, "no estate named 'ghost' is registered. Run `mootx01 db list`.");
    assert_eq!(run(DbCommand::Open { name: "ghost".into() }), ExitCode::from(1));
}
