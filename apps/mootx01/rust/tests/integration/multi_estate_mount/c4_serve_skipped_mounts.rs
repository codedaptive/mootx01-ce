// codechi:test zit
//! § 5.17 check 4: a mount whose directory is missing is skipped and the serve carries on.

use std::path::Path;

use super::assertions::assert_absent_mount_skipped_and_served;
use super::fixtures::{catalog_bytes, create_plaintext, remove_estate_directory, set_mounted};
use super::scratch_tree::Scratch;
use super::serve_runs::{free_port, serve_until_file};

fn skipped_recorded_missing_directory(name: &str, directory: &Path) -> String {
    format!(
        "mootx01 serve: mount '{name}' skipped: no estate at {}; run `mootx01 db unmount {name}`.",
        directory.display()
    )
}

fn skipped_argv_missing_directory(name: &str, directory: &Path) -> String {
    format!(
        "mootx01 serve: mount '{name}' skipped: no estate at {}; remove `--mount {name}` from the command.",
        directory.display()
    )
}

fn skipped_recorded_and_argv_missing_directory(name: &str, directory: &Path) -> String {
    format!(
        "mootx01 serve: mount '{name}' skipped: no estate at {}; run `mootx01 db unmount {name}` and remove `--mount {name}` from the command.",
        directory.display()
    )
}

#[test]
fn c4_serve_recorded_mount_with_missing_directory_is_skipped_over_an_explicit_http_port() {
    let s = Scratch::new();
    create_plaintext(&s, "lab");
    create_plaintext(&s, "work");
    set_mounted(&s, &["lab", "work"]);
    remove_estate_directory(&s, "lab");
    let catalog = catalog_bytes(&s);
    let port = free_port().to_string();
    let marker = s.estate_dir("work").join("estate.pid");
    let (opened, stderr) = serve_until_file(&s, &["serve", "--http", &port], &[], &marker);
    assert_absent_mount_skipped_and_served(opened, &stderr, &skipped_recorded_missing_directory("lab", &s.estate_dir("lab")), &s.estate_dir("lab"));
    assert_eq!(catalog_bytes(&s), catalog, "serve never writes the catalog");
}

#[test]
fn c4_serve_recorded_mount_with_missing_directory_is_skipped_over_the_http_port_env() {
    let s = Scratch::new();
    create_plaintext(&s, "lab");
    create_plaintext(&s, "work");
    set_mounted(&s, &["lab", "work"]);
    remove_estate_directory(&s, "lab");
    let catalog = catalog_bytes(&s);
    let port = free_port().to_string();
    let marker = s.estate_dir("work").join("estate.pid");
    let (opened, stderr) = serve_until_file(&s, &["serve"], &[("MOOTX01_HTTP_PORT", port.as_str())], &marker);
    assert_absent_mount_skipped_and_served(opened, &stderr, &skipped_recorded_missing_directory("lab", &s.estate_dir("lab")), &s.estate_dir("lab"));
    assert_eq!(catalog_bytes(&s), catalog, "serve never writes the catalog");
}

#[test]
fn c4_serve_mount_argv_with_missing_directory_is_skipped() {
    let s = Scratch::new();
    create_plaintext(&s, "lab");
    create_plaintext(&s, "work");
    remove_estate_directory(&s, "lab");
    let catalog = catalog_bytes(&s);
    let port = free_port().to_string();
    let marker = s.estate_dir("work").join("estate.pid");
    let (opened, stderr) = serve_until_file(&s, &["serve", "--http", &port, "--mount", "lab", "--mount", "work"], &[], &marker);
    assert_absent_mount_skipped_and_served(opened, &stderr, &skipped_argv_missing_directory("lab", &s.estate_dir("lab")), &s.estate_dir("lab"));
    assert_eq!(catalog_bytes(&s), catalog, "serve never writes the catalog");
}

#[test]
fn c4_serve_recorded_mount_also_given_by_argv_is_skipped_with_the_unmount_and_remove_argument_hint() {
    let s = Scratch::new();
    create_plaintext(&s, "lab");
    create_plaintext(&s, "work");
    set_mounted(&s, &["lab"]);
    remove_estate_directory(&s, "lab");
    let catalog = catalog_bytes(&s);
    let port = free_port().to_string();
    let marker = s.estate_dir("work").join("estate.pid");
    let (opened, stderr) = serve_until_file(&s, &["serve", "--http", &port, "--mount", "lab", "--mount", "work"], &[], &marker);
    assert_absent_mount_skipped_and_served(opened, &stderr, &skipped_recorded_and_argv_missing_directory("lab", &s.estate_dir("lab")), &s.estate_dir("lab"));
    assert_eq!(catalog_bytes(&s), catalog, "serve never writes the catalog");
}

#[test]
fn c4_serve_recorded_mount_given_by_argv_on_a_non_active_estate_is_skipped_with_the_remove_argument_hint() {
    let s = Scratch::new();
    create_plaintext(&s, "lab");
    create_plaintext(&s, "work");
    set_mounted(&s, &["lab"]);
    remove_estate_directory(&s, "lab");
    let catalog = catalog_bytes(&s);
    let port = free_port().to_string();
    let marker = s.estate_dir("work").join("estate.pid");
    let (opened, stderr) = serve_until_file(&s, &["serve", "--db", "work", "--http", &port, "--mount", "lab"], &[], &marker);
    assert_absent_mount_skipped_and_served(opened, &stderr, &skipped_argv_missing_directory("lab", &s.estate_dir("lab")), &s.estate_dir("lab"));
    assert_eq!(catalog_bytes(&s), catalog, "serve never writes the catalog");
}
