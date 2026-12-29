//! Integration: drain pays an owed root rebuild or refuses to report settlement.

#![cfg(unix)]

extern crate sqlcipher;

#[path = "../support/drain_child.rs"]
mod drain_child;

use std::path::Path;
use std::sync::Mutex;

use aria_mcp::estate_registry::EstateRegistry;
use mootx01_cli::commands::drain::run_with;
use mootx01_cli::exit;

use drain_child::{child_root, drain_in_child, exit_with, selector};

#[test]
fn drain_pays_the_owed_root_rebuild_before_settlement() {
    if let Some(root) = child_root() {
        let settled = Mutex::new(false);
        let observe = |_: &Path| *settled.lock().unwrap() = true;
        let code = run_with(Some(selector(&root)), Some(&observe), None);
        assert!(*settled.lock().unwrap());
        exit_with(code);
    }

    let (status, stderr, _) = drain_in_child("drain_pays_the_owed_root_rebuild_before_settlement");

    assert_eq!(status, Some(i32::from(exit::OK)), "{stderr}");
    let root = stderr.lines().position(|line| line == "mootx01 drain: root-rebuild — 1 paid, 0 remaining");
    let settled = stderr.lines().position(|line| line.starts_with("mootx01 drain: duties settled for "));
    assert!(matches!((root, settled), (Some(root), Some(settled)) if root < settled), "{stderr}");
    assert!(!stderr.contains("roots still owed"), "{stderr}");
}

#[test]
fn drain_refuses_settlement_if_the_root_rebuild_is_still_owed() {
    if let Some(root) = child_root() {
        let settled = Mutex::new(false);
        let observe = |_: &Path| *settled.lock().unwrap() = true;
        let tickets = Mutex::new(Vec::new());
        let registry = Mutex::new(None);
        let opened = |reg: &EstateRegistry| {
            tickets.lock().unwrap().push(reg.coord.lock().unwrap().foreground_gate().enter());
            *registry.lock().unwrap() = Some(reg.clone());
        };
        let code = run_with(Some(selector(&root)), Some(&observe), Some(&opened));
        assert!(!*settled.lock().unwrap());
        assert_eq!(tickets.lock().unwrap().len(), 1);
        assert!(registry.lock().unwrap().as_ref().unwrap().coord.lock().unwrap().handles().is_empty());
        exit_with(code);
    }

    let (status, stderr, name) = drain_in_child("drain_refuses_settlement_if_the_root_rebuild_is_still_owed");

    assert_eq!(status, Some(i32::from(exit::FAILURE)), "{stderr}");
    assert!(stderr.lines().any(|line| line == format!("mootx01 drain: roots still owed for {name}")), "{stderr}");
    assert!(!stderr.contains("duties settled"), "{stderr}");
}
