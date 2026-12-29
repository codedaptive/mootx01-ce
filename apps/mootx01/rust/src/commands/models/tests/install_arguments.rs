// codechi:test zit
//! commands/models/tests/install_arguments.rs — `models install` takes one package id or `--defaults`.

use crate::cli::ModelsCommand;

#[test]
fn models_install_takes_one_package_id_or_defaults() {
    let parse = |args: &[&str]| crate::cli::parse(&args.iter().map(|a| a.to_string()).collect::<Vec<_>>());
    assert_eq!(parse(&["models", "install", "kgf-tiny"]).unwrap(), crate::cli::Command::Models(ModelsCommand::Install {
        id: Some("kgf-tiny".into()), manifest: None, db: None }));
    assert_eq!(parse(&["models", "install", "--defaults", "--manifest", "/m.json", "--db", "/e/x"]).unwrap(),
        crate::cli::Command::Models(ModelsCommand::Install { id: None, manifest: Some("/m.json".into()), db: Some("/e/x".into()) }));
    for bad in [&["models", "install"][..], &["models", "install", "a", "--defaults"], &["models", "install", "a", "b"],
                &["models", "install", "--bogus"], &["models", "remove"]] {
        assert!(parse(bad).is_err(), "{bad:?}");
    }
    assert_eq!(parse(&["models", "install"]).unwrap_err().0, "Error: 'models install' takes one package id, or --defaults.");
}
