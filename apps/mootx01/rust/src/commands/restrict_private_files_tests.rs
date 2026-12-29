// codechi:test zut
#![cfg(unix)]

use std::cell::RefCell;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use super::restrict_private_files;
use crate::commands::key_target::KeyTarget;
use crate::commands::owner_only_pass_error::OwnerOnlyPassError;
use crate::commands::target_refusal::TargetRefusal;

// Deliberately neither Debug nor Send.
struct Target {
    path: PathBuf,
    _not_send: std::rc::Rc<()>,
}

fn target(path: &Path) -> Target {
    Target { path: path.to_path_buf(), _not_send: std::rc::Rc::new(()) }
}

fn assert_file_error(result: Result<(), OwnerOnlyPassError>, path: &str, kind: ErrorKind, message: &str) {
    match result {
        Err(OwnerOnlyPassError::File(failure)) => {
            assert_eq!(failure.path, PathBuf::from(path));
            assert_eq!(failure.source.kind(), kind);
            assert_eq!(failure.source.to_string(), message);
        }
        other => panic!("expected file failure, got {other:?}"),
    }
}

#[test]
fn opens_all_targets_before_restricting_their_own_handles_and_key() {
    let paths = [PathBuf::from("/est/first"), PathBuf::from("/est/second")];
    let events = RefCell::new(Vec::new());
    let key = KeyTarget {
        name: PathBuf::from("registry"),
        owned_by_runner: &mut || { events.borrow_mut().push("key open".to_owned()); Ok(Some(true)) },
        restrict: &mut || { events.borrow_mut().push("key restrict".to_owned()); Ok(()) },
    };
    let result = restrict_private_files(&paths, Some(key), &mut |path| {
        events.borrow_mut().push(format!("open {}", path.display()));
        Ok(target(path))
    }, &mut |opened: Target| {
        events.borrow_mut().push(format!("restrict {}", opened.path.display()));
        Ok(())
    });
    assert_eq!(result.unwrap(), ());
    assert_eq!(events.into_inner(), ["open /est/first", "open /est/second", "key open", "restrict /est/first", "restrict /est/second", "key restrict"]);
}

#[test]
fn redirected_refuses_before_any_file_or_key_restriction() {
    let paths: Vec<_> = ["/est/first", "/est/redirect", "/est/last"].into_iter().map(PathBuf::from).collect();
    let mut opened = Vec::new();
    let mut restricted = Vec::new();
    let mut key_restricted = false;
    let key = KeyTarget {
        name: PathBuf::from("registry"),
        owned_by_runner: &mut || Ok(Some(true)),
        restrict: &mut || { key_restricted = true; Ok(()) },
    };
    let result = restrict_private_files(&paths, Some(key), &mut |path| {
        opened.push(path.to_path_buf());
        if path == Path::new("/est/redirect") { Err(TargetRefusal::Redirected) } else { Ok(target(path)) }
    }, &mut |opened: Target| { restricted.push(opened.path); Ok(()) });
    match result {
        Err(OwnerOnlyPassError::Redirected { path }) => assert_eq!(path, PathBuf::from("/est/redirect")),
        other => panic!("expected redirected refusal: {other:?}"),
    }
    assert_eq!(opened, vec![PathBuf::from("/est/first"), PathBuf::from("/est/redirect")]);
    assert!(restricted.is_empty());
    assert!(!key_restricted);
}

#[test]
fn missing_is_silent_and_other_files_are_restricted() {
    let paths: Vec<_> = ["/est/first", "/est/missing", "/est/last"].into_iter().map(PathBuf::from).collect();
    let mut restricted = Vec::new();
    let result = restrict_private_files(&paths, None, &mut |path| {
        if path == Path::new("/est/missing") { Err(TargetRefusal::Missing) } else { Ok(target(path)) }
    }, &mut |opened: Target| { restricted.push(opened.path); Ok(()) });
    assert_eq!(result.unwrap(), ());
    assert_eq!(restricted, vec![PathBuf::from("/est/first"), PathBuf::from("/est/last")]);
}

#[cfg(unix)]
#[test]
fn invalid_paths_refuse_before_opening_them_or_restricting_any_target() {
    for bad in ["est/db.key", "/est/../db.key", "/est/./db.key"] {
        let paths = [PathBuf::from("/est/first"), PathBuf::from(bad)];
        let mut opened = Vec::new();
        let mut restricted = Vec::new();
        let mut key_restricted = false;
        let key = KeyTarget { name: PathBuf::from("registry"), owned_by_runner: &mut || Ok(Some(true)), restrict: &mut || { key_restricted = true; Ok(()) } };
        let result = restrict_private_files(&paths, Some(key), &mut |path| { opened.push(path.to_path_buf()); Ok(target(path)) }, &mut |t: Target| { restricted.push(t.path); Ok(()) });
        assert_file_error(result, bad, ErrorKind::InvalidInput, "owner-only access list: the path is not absolute or has a . or .. component");
        assert_eq!(opened, vec![PathBuf::from("/est/first")]);
        assert!(restricted.is_empty());
        assert!(!key_restricted);
    }
}

#[test]
fn phase_one_refusals_stop_before_any_file_or_key_restriction() {
    for case in 0..3 {
        let paths = [PathBuf::from("/est/first"), PathBuf::from("/est/second"), PathBuf::from("/est/third")];
        let mut opened = Vec::new();
        let mut restricted = Vec::new();
        let mut key_restricted = false;
        let key = KeyTarget { name: PathBuf::from("registry"), owned_by_runner: &mut || Ok(Some(true)), restrict: &mut || { key_restricted = true; Ok(()) } };
        let result = restrict_private_files(&paths, Some(key), &mut |path| {
            opened.push(path.to_path_buf());
            if path == Path::new("/est/second") {
                return Err(match case { 0 => TargetRefusal::NotOwned, 1 => TargetRefusal::NoAccessLists, _ => TargetRefusal::Io(io::Error::new(ErrorKind::PermissionDenied, "open denied")) });
            }
            Ok(target(path))
        }, &mut |t: Target| { restricted.push(t.path); Ok(()) });
        match case {
            0 => match result { Err(OwnerOnlyPassError::NotOwnedByRunner { path }) => assert_eq!(path, PathBuf::from("/est/second")), other => panic!("expected ownership refusal: {other:?}") },
            1 => match result { Err(OwnerOnlyPassError::VolumeKeepsNoAccessLists { path }) => assert_eq!(path, PathBuf::from("/est/second")), other => panic!("expected volume refusal: {other:?}") },
            _ => assert_file_error(result, "/est/second", ErrorKind::PermissionDenied, "open denied"),
        }
        assert_eq!(opened, vec![PathBuf::from("/est/first"), PathBuf::from("/est/second")]);
        assert!(restricted.is_empty());
        assert!(!key_restricted);
    }
}

#[test]
fn every_phase_two_refusal_is_a_file_failure_and_stops() {
    for case in 0..5 {
        let paths: Vec<_> = ["/est/first", "/est/second", "/est/third"].into_iter().map(PathBuf::from).collect();
        let mut restricted = Vec::new();
        let mut key_restricted = false;
        let key = KeyTarget { name: PathBuf::from("registry"), owned_by_runner: &mut || Ok(Some(true)), restrict: &mut || { key_restricted = true; Ok(()) } };
        let result = restrict_private_files(&paths, Some(key), &mut |path| Ok(target(path)), &mut |t: Target| {
            restricted.push(t.path.clone());
            if t.path == Path::new("/est/second") {
                return Err(match case { 0 => TargetRefusal::Missing, 1 => TargetRefusal::Redirected, 2 => TargetRefusal::NotOwned, 3 => TargetRefusal::NoAccessLists, _ => TargetRefusal::Io(io::Error::new(ErrorKind::BrokenPipe, "restriction failed")) });
            }
            Ok(())
        });
        let (kind, message) = match case {
            0 => (ErrorKind::NotFound, "owner-only access list: the entry does not exist"),
            1 => (ErrorKind::Other, "owner-only access list: the path is a link, a placeholder or a redirected path"),
            2 => (ErrorKind::PermissionDenied, "owner-only access list: the entry belongs to another account"),
            3 => (ErrorKind::Unsupported, "owner-only access list: the volume keeps no access lists"),
            _ => (ErrorKind::BrokenPipe, "restriction failed"),
        };
        assert_file_error(result, "/est/second", kind, message);
        assert_eq!(restricted, vec![PathBuf::from("/est/first"), PathBuf::from("/est/second")]);
        assert!(!key_restricted);
    }
}

#[test]
fn key_ownership_refusal_or_error_prevents_all_restrictions() {
    for case in 0..2 {
        let mut restricted = Vec::new();
        let mut key_restricted = false;
        let key = KeyTarget {
            name: PathBuf::from("registry"),
            owned_by_runner: &mut || if case == 0 { Ok(Some(false)) } else { Err(io::Error::new(ErrorKind::PermissionDenied, "key owner denied")) },
            restrict: &mut || { key_restricted = true; Ok(()) },
        };
        let result = restrict_private_files(&[PathBuf::from("/est/first")], Some(key), &mut |path| Ok(target(path)), &mut |t: Target| { restricted.push(t.path); Ok(()) });
        if case == 0 {
            match result { Err(OwnerOnlyPassError::NotOwnedByRunner { path }) => assert_eq!(path, PathBuf::from("registry")), other => panic!("expected key refusal: {other:?}") }
        } else {
            assert_file_error(result, "registry", ErrorKind::PermissionDenied, "key owner denied");
        }
        assert!(restricted.is_empty());
        assert!(!key_restricted);
    }
}

#[test]
fn absent_or_missing_key_is_skipped_but_files_are_restricted() {
    for case in 0..2 {
        let mut restricted = Vec::new();
        let mut key_restricted = false;
        let key = KeyTarget {
            name: PathBuf::from("registry"),
            owned_by_runner: &mut || if case == 0 { Ok(None) } else { Err(io::Error::new(ErrorKind::NotFound, "key vanished")) },
            restrict: &mut || { key_restricted = true; Ok(()) },
        };
        let result = restrict_private_files(&[PathBuf::from("/est/first")], Some(key), &mut |path| Ok(target(path)), &mut |t: Target| { restricted.push(t.path); Ok(()) });
        assert_eq!(result.unwrap(), ());
        assert_eq!(restricted, vec![PathBuf::from("/est/first")]);
        assert!(!key_restricted);
    }
}

#[test]
fn key_restriction_error_follows_files_and_names_key() {
    let mut restricted = Vec::new();
    let key = KeyTarget { name: PathBuf::from("registry"), owned_by_runner: &mut || Ok(Some(true)), restrict: &mut || Err(io::Error::new(ErrorKind::PermissionDenied, "key access denied")) };
    let result = restrict_private_files(&[PathBuf::from("/est/first")], Some(key), &mut |path| Ok(target(path)), &mut |t: Target| { restricted.push(t.path); Ok(()) });
    assert_file_error(result, "registry", ErrorKind::PermissionDenied, "key access denied");
    assert_eq!(restricted, vec![PathBuf::from("/est/first")]);
}

#[test]
fn not_found_during_key_restriction_is_skipped() {
    let mut key_restricted = false;
    let key = KeyTarget { name: PathBuf::from("registry"), owned_by_runner: &mut || Ok(Some(true)), restrict: &mut || { key_restricted = true; Err(io::Error::new(ErrorKind::NotFound, "key vanished")) } };
    let mut restricted = Vec::new();
    let result = restrict_private_files(&[PathBuf::from("/est/first")], Some(key), &mut |path| Ok(target(path)), &mut |t: Target| { restricted.push(t.path); Ok(()) });
    assert_eq!(result.unwrap(), ());
    assert_eq!(restricted, vec![PathBuf::from("/est/first")]);
    assert!(key_restricted);
}
