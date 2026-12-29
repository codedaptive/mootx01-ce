// codechi:test zit
//! Unit tests for `parse_serve`.

use crate::cli::cli_test_support::{p, strings};
use crate::cli::{Command, HttpMode};

#[test]
fn serve_defaults() {
    assert_eq!(p(&["serve"]).unwrap(), Command::Serve { db: None, http: None, frozen: false, in_memory: false, mount: Vec::new() });
    assert_eq!(p(&["serve", "--in-memory"]).unwrap(), Command::Serve { db: None, http: None, frozen: false, in_memory: true, mount: Vec::new() });
}

#[test]
fn serve_flags() {
    assert_eq!(
        p(&["serve", "--db", "work", "--http", "4242"]).unwrap(),
        Command::Serve { db: Some("work".into()), http: Some(HttpMode::Port(4242)), frozen: false, in_memory: false, mount: Vec::new() }
    );
    assert_eq!(
        p(&["serve", "--http", "auto"]).unwrap(),
        Command::Serve { db: None, http: Some(HttpMode::Auto), frozen: false, in_memory: false, mount: Vec::new() }
    );
    assert_eq!(
        p(&["serve", "--frozen", "--db", "clone"]).unwrap(),
        Command::Serve { db: Some("clone".into()), http: None, frozen: true, in_memory: false, mount: Vec::new() }
    );
}

#[test]
fn serve_mount_repeats_in_argv_order() {
    assert_eq!(
        p(&["serve", "--http", "auto", "--mount", "lab", "--mount", "work"]).unwrap(),
        Command::Serve {
            db: None,
            http: Some(HttpMode::Auto),
            frozen: false,
            in_memory: false,
            mount: strings(&["lab", "work"]),
        }
    );
}

#[test]
fn serve_mount_without_a_value_is_a_usage_error() {
    let err = p(&["serve", "--mount"]).unwrap_err();
    assert_eq!(err.0, "Error: '--mount' requires a value.");
}

#[test]
fn serve_bad_port_is_usage_error() {
    assert!(p(&["serve", "--http", "nope"]).is_err());
}
