// codechi:test zit
//! Unit tests of the foreign-write gate: owner re-entry, foreign writes and brackets waiting.

use super::*;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

#[test]
fn owner_and_reentrant_writes_never_wait() {
    let coord = TxCoordinator::new();
    coord.acquire();
    let _owner = coord.write_turn();
    coord.release_if_closed(0);
    let outer = coord.write_turn();
    let _inner = coord.write_turn();
    drop(outer);
}

#[test]
fn foreign_write_waits_for_the_bracket() {
    let coord = Arc::new(TxCoordinator::new());
    coord.acquire();
    let done = Arc::new(AtomicBool::new(false));
    let writer = {
        let (coord, done) = (coord.clone(), done.clone());
        thread::spawn(move || {
            let _turn = coord.write_turn();
            done.store(true, Ordering::SeqCst);
        })
    };
    thread::sleep(Duration::from_millis(200));
    assert!(!done.load(Ordering::SeqCst), "a foreign write ran inside the open bracket");
    coord.release_if_closed(0);
    writer.join().unwrap();
    assert!(done.load(Ordering::SeqCst));
}

#[test]
fn bracket_waits_for_a_write_in_flight() {
    let coord = Arc::new(TxCoordinator::new());
    let turn = coord.write_turn();
    let opened = Arc::new(AtomicBool::new(false));
    let opener = {
        let (coord, opened) = (coord.clone(), opened.clone());
        thread::spawn(move || {
            coord.acquire();
            opened.store(true, Ordering::SeqCst);
            coord.release_if_closed(0);
        })
    };
    thread::sleep(Duration::from_millis(200));
    assert!(!opened.load(Ordering::SeqCst), "a bracket opened while a plain write was in flight");
    drop(turn);
    opener.join().unwrap();
    assert!(opened.load(Ordering::SeqCst));
}
