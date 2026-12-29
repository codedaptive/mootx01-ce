// codechi:test rit
use std::path::Path;

use std::process::ExitCode;

use genius_locus_kit::{EstateBackend, EstateCatalog, EstateCatalogError};
use persistence_kit::INSTALL_KEY_FILE;

use super::super::*;
use super::support::*;
use crate::exit;
use crate::test_support::InstallTreeHomeOverride;

enum Expect {
    Nothing,
    Exactly(String),
}

fn estate_with_files(name: &str, directory: &Path, files: &[&str]) {
    EstateCatalog::open().unwrap().register(name, directory, EstateBackend::Sqlite).unwrap();
    std::fs::create_dir_all(directory).unwrap();
    for file in files {
        std::fs::write(directory.join(file), b"x").unwrap();
    }
}

fn two_estates_one_inside(c: &Configured) -> Expect {
    estate_with_files("inside", &c.home.join(".mootx01/work"), &["estate.sqlite", INSTALL_KEY_FILE]);
    estate_with_files("outside", &c.root.join("elsewhere/work"), &["estate.sqlite"]);
    let tree = c.home.join(".mootx01").display().to_string();
    Expect::Exactly(format!(
        "refused: uninstall removes {tree}, and these registered estates have files inside it:\n  \
         inside: {tree}/work/db.key\n  \
         inside: {tree}/work/estate.sqlite\n\
         Move each estate's folder outside {tree} and register it at its new path, or delete it with `mootx01 db delete <name>`; then run uninstall again. Nothing was removed."
    ))
}

fn estate_outside(c: &Configured) -> Expect {
    estate_with_files("outside", &c.root.join("elsewhere/work"), &["estate.sqlite", INSTALL_KEY_FILE]);
    Expect::Nothing
}

fn unreadable_catalog(c: &Configured) -> Expect {
    std::fs::create_dir_all(&c.configuration).unwrap();
    std::fs::write(EstateCatalog::catalog_path(), [0xff, 0x00, 0x7b, 0x67]).unwrap();
    let Err(EstateCatalogError::UnreadableCatalog { detail, .. }) = EstateCatalog::load() else {
        panic!("setup: the catalog must read as unreadable");
    };
    Expect::Exactly(format!(
        "refused: cannot read the estate catalog {}: {detail}. Nothing was removed.",
        c.configuration.join("estatecatalog.json").display()
    ))
}

fn missing_catalog(_: &Configured) -> Expect {
    Expect::Nothing
}

#[test]
fn inside_tree_stop_names_registered_files_inside_the_tree_and_writes_nothing() {
    let rows: [(&str, fn(&Configured) -> Expect); 4] = [
        ("two estates, one inside the tree", two_estates_one_inside),
        ("estate outside the tree", estate_outside),
        ("unreadable catalog", unreadable_catalog),
        ("missing catalog", missing_catalog),
    ];
    let mut failures = Vec::new();
    for (name, setup) in rows {
        let c = configured("inside-tree-stop");
        let expected = setup(&c);
        let _home = InstallTreeHomeOverride::set(&c.home);
        let catalog_before = std::fs::read(EstateCatalog::catalog_path()).ok();
        let actual = inside_tree_stop();
        let matches = match (&expected, &actual) {
            (Expect::Nothing, None) => true,
            (Expect::Exactly(text), Some(found)) => text == found,
            _ => false,
        };
        if !matches {
            failures.push(format!("{name}: got {actual:?}"));
        }
        if std::fs::read(EstateCatalog::catalog_path()).ok() != catalog_before {
            failures.push(format!("{name}: the catalog changed"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn run_without_a_target_stops_before_removing_anything_for_an_estate_inside_the_tree() {
    let rows: [(&str, Option<Vec<String>>, u8); 2] = [
        ("full uninstall", None, exit::FAILURE),
        ("targeted uninstall selecting nothing", Some(vec![]), exit::OK),
    ];
    let mut failures = Vec::new();
    for (name, target, code) in rows {
        let c = configured("inside-tree-run");
        let directory = c.home.join(".mootx01/work");
        estate_with_files("inside", &directory, &["estate.sqlite", INSTALL_KEY_FILE]);
        let _home = InstallTreeHomeOverride::set(&c.home);
        assert!(inside_tree_stop().is_some(), "{name}: setup: the stop must fire, or run would act on the real home");
        let actual = run(target, None, true, false);
        if actual != ExitCode::from(code) {
            failures.push(format!("{name}: got {actual:?}"));
        }
        for file in ["estate.sqlite", INSTALL_KEY_FILE] {
            if !directory.join(file).is_file() {
                failures.push(format!("{name}: {file} was removed"));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
